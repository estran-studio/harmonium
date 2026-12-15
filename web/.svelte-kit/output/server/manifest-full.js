export const manifest = (() => {
function __memo(fn) {
	let value;
	return () => value ??= (value = fn());
}

return {
	appDir: "_app",
	appPath: "_app",
	assets: new Set(["logo/mark-dark.svg","logo/mark-light.svg","logo/mark-mono.svg","robots.txt","soundfonts/musescore-general.sf3","test.sf2"]),
	mimeTypes: {".svg":"image/svg+xml",".txt":"text/plain"},
	_: {
		client: {start:"_app/immutable/entry/start.CCB7FIqH.js",app:"_app/immutable/entry/app.rb2ldpww.js",imports:["_app/immutable/entry/start.CCB7FIqH.js","_app/immutable/chunks/D39yVPu8.js","_app/immutable/chunks/b1DmY8iR.js","_app/immutable/chunks/C2nsiep9.js","_app/immutable/entry/app.rb2ldpww.js","_app/immutable/chunks/b1DmY8iR.js","_app/immutable/chunks/djBKpMS9.js","_app/immutable/chunks/BTCbOY7F.js","_app/immutable/chunks/C2nsiep9.js","_app/immutable/chunks/iYSaypM6.js"],stylesheets:[],fonts:[],uses_env_dynamic_public:false},
		nodes: [
			__memo(() => import('./nodes/0.js')),
			__memo(() => import('./nodes/1.js')),
			__memo(() => import('./nodes/2.js'))
		],
		remotes: {
			
		},
		routes: [
			{
				id: "/",
				pattern: /^\/$/,
				params: [],
				page: { layouts: [0,], errors: [1,], leaf: 2 },
				endpoint: null
			}
		],
		prerendered_routes: new Set([]),
		matchers: async () => {
			
			return {  };
		},
		server_assets: {}
	}
}
})();
