"""Responses 协议的本地人工探针服务，仅使用合成数据。"""
import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

TEXT = {"type": "message", "role": "assistant", "status": "completed", "id": "msg_probe", "content": [{"type": "output_text", "text": "中文完成", "annotations": []}]}
REASON = {"type": "reasoning", "id": "rs_probe", "summary": [], "encrypted_content": "opaque-synthetic-state"}
CALL = {"type": "function_call", "id": "fc_probe", "call_id": "call_probe", "name": "echo", "arguments": '{"text":"中文"}', "status": "completed"}

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_): pass
    def do_POST(self):
        try:
            body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            case = self.path.strip('/').split('/')[0]
            if case == 'legacy':
                assert self.path.endswith('/chat/completions') and 'messages' in body and 'input' not in body
                data = 'data: ' + json.dumps({'choices':[{'delta':{'content':'中文完成'},'finish_reason':'stop'}], 'usage':{'prompt_tokens':31,'completion_tokens':7}}) + '\n\ndata: [DONE]\n\n'
            else:
                assert self.path.endswith('/responses') and body['store'] is False and 'messages' not in body and 'stream_options' not in body
                assert body['reasoning']['effort'] == 'high' and 'reasoning_effort' not in body
                output = [TEXT]
                status = 'completed'
                if case == 'call':
                    assert body['tools'][0]['type'] == 'function' and body['tools'][0]['strict'] is False and 'function' not in body['tools'][0]
                    output = [REASON, CALL]
                if case == 'continue':
                    assert body['input'][-3:] == [REASON, CALL, {'type':'function_call_output','call_id':'call_probe','output':'合成结果'}]
                if case == 'badargs': output = [dict(CALL, arguments='{')]
                if case == 'refusal': output = [dict(TEXT,content=[{'type':'refusal','refusal':'合成拒绝'}])]
                response = {'status':status,'output':output,'usage':{'input_tokens':31,'output_tokens':7}}
                if case == 'incomplete': response.update(status='incomplete', incomplete_details={'reason':'max_output_tokens'})
                if case == 'json':
                    assert body['stream'] is False and body['text']['format']['type'] == 'json_object' and body['max_output_tokens'] == 1024
                    self.send_response(200); self.send_header('Content-Type','application/json'); self.end_headers()
                    self.wfile.write(json.dumps(response).encode()); return
                events = []
                if case in ['continue','fragmented','early','incomplete','cancel']:
                    events.append({'type':'response.output_text.delta','delta':'中文'})
                if case == 'summary': events.append({'type':'response.reasoning_summary_text.delta','delta':'合成摘要'})
                if case == 'error': events.append({'type':'error','message':'probe-secret','code':'context_length_exceeded'})
                elif case not in ['early','cancel']:
                    events.append({'type': 'response.incomplete' if case == 'incomplete' else 'response.completed', 'response':response})
                data = ''.join('event: message\r\n' + ''.join('data: '+line+'\r\n' for line in json.dumps(event,ensure_ascii=False,indent=2).splitlines())+'\r\n' for event in events)
                if case == 'fragmented': data = data.rstrip('\r\n')
            self.send_response(200); self.send_header('Content-Type','text/event-stream'); self.end_headers()
            raw = data.encode()
            for offset in range(0,len(raw),2):
                self.wfile.write(raw[offset:offset+2]); self.wfile.flush()
            if case == 'cancel': time.sleep(2)
        except (BrokenPipeError,ConnectionResetError): pass
        except Exception as error:
            print('probe_server_failure='+repr(error), flush=True)
            try: self.send_error(500, 'probe validation failed')
            except Exception: pass

server = ThreadingHTTPServer(('127.0.0.1',0),Handler)
print(server.server_address[1],flush=True)
server.serve_forever()
