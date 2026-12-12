define_component(#{
 metadata: #{
  id:"components/watch_timer",
  "export":"WatchTimer",
  version:"0.1.0",
  runtime_api:#{min_inclusive:2,max_exclusive:3},
  dependencies:[],
  capabilities:#{"alloy.git":"*","alloy.awake":"*","alloy.audio":"*"},
  assets:[]
 },
 schema: #{
  props: #{
   key: #{schema:#{type:"string"},required:true,sensitive:false},
   root: #{schema:#{type:"string"},required:true,sensitive:false},
   on_watch: #{schema:#{type:"callback"},required:true,sensitive:false},
   on_awake: #{schema:#{type:"callback"},required:true,sensitive:false},
   on_audio: #{schema:#{type:"callback"},required:true,sensitive:false},
   on_summaries: #{schema:#{type:"callback"},required:true,sensitive:false}
  },
  state:#{fields:#{}},
  events:#{
   watch:#{payload:#{type:"ui_value"}},
   awake:#{payload:#{type:"ui_value"}},
   audio:#{payload:#{type:"ui_value"}},
   summaries:#{payload:#{type:"ui_value"}}
  },
  effects:["awake","audio","watch","summaries"],
  slots:#{},
  parts:["root"]
 },
 render:Fn("render_subscriptions")
});
fn noop(ctx,deps) {}
fn emit_watch(ctx,payload) {ctx.emit("watch",payload);}
fn emit_watch_err(ctx,error) {ctx.emit("watch",#{error:`${error}`});}
fn emit_awake(ctx,payload) {ctx.emit("awake",payload);}
fn emit_audio(ctx,payload) {ctx.emit("audio",payload);}
fn emit_summaries(ctx,payload) {ctx.emit("summaries",payload);}
fn ignore_err(ctx,error) {}
fn start_awake(ctx,deps) {
 ctx.start_subscription("alloy.awake","subscribe",(),Fn("emit_awake"),Fn("ignore_err"),#{delivery:"latest",capacity:4,throttle_ms:0});
}
fn start_audio(ctx,deps) {
 ctx.start_subscription("alloy.audio","subscribe",(),Fn("emit_audio"),Fn("ignore_err"),#{delivery:"latest",capacity:4,throttle_ms:0});
}
fn start_watch(ctx,root) {
 if root == "" {return;}
 ctx.start_subscription("alloy.git","watch",#{root:root},Fn("emit_watch"),Fn("emit_watch_err"),#{delivery:"latest",capacity:4,throttle_ms:0});
}
fn start_summaries(ctx,deps) {
 ctx.start_subscription("alloy.git","project_summaries",(),Fn("emit_summaries"),Fn("ignore_err"),#{delivery:"latest",capacity:2,throttle_ms:0});
}
fn WatchTimer(props) {render_component("components/watch_timer",props)}
fn render_subscriptions(ctx,props) {
 effect("awake",true,Fn("start_awake"),Fn("noop"));
 effect("audio",true,Fn("start_audio"),Fn("noop"));
 effect("watch",props.root,Fn("start_watch"),Fn("noop"));
 effect("summaries",true,Fn("start_summaries"),Fn("noop"));
 row([])
}
