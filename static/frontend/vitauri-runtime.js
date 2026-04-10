function createHostElement(type, props) {
	return {
		$$typeof: Symbol.for("react.element"),
		type,
		key: null,
		ref: null,
		props,
	};
}

export function View(props) {
	return createHostElement("View", props);
}

export function Text(props) {
	return createHostElement("Text", props);
}

export function Button(props) {
	return createHostElement("Button", props);
}

export function invoke(command, payload = {}) {
	return {
		__vitauriAction: "invoke",
		command,
		payload,
	};
}
