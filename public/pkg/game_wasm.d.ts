/* tslint:disable */
/* eslint-disable */

export class GameEngine {
    free(): void;
    [Symbol.dispose](): void;
    get_buffer_ptr(): number;
    get_pos_x(): number;
    get_pos_y(): number;
    is_spotted(): boolean;
    constructor(pos_x: number, pos_y: number);
    set_input(mask: number): void;
    update(): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gameengine_free: (a: number, b: number) => void;
    readonly gameengine_get_buffer_ptr: (a: number) => number;
    readonly gameengine_get_pos_x: (a: number) => number;
    readonly gameengine_get_pos_y: (a: number) => number;
    readonly gameengine_is_spotted: (a: number) => number;
    readonly gameengine_new: (a: number, b: number) => number;
    readonly gameengine_set_input: (a: number, b: number) => void;
    readonly gameengine_update: (a: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
