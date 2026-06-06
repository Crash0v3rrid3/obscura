// TypeScript declarations for `rust-javascript-obfuscator`.
//
// The `Options` interface mirrors upstream `javascript-obfuscator`'s `TInputOptions`,
// matching the camelCase serde representation of `ObfuscatorOptions` in
// `crates/obfuscator-core/src/options.rs`.

export type Target = 'browser' | 'browser-no-eval' | 'node';

export type StringArrayEncoding = 'none' | 'base64' | 'rc4';

export type IdentifierNamesGenerator =
  | 'dictionary'
  | 'hexadecimal'
  | 'hexadecimal-number'
  | 'mangled'
  | 'mangled-shuffled';

export type SourceMapMode = 'inline' | 'separate';

export type SourceMapSourcesMode = 'sources' | 'sources-content';

export type OptionsPreset = 'default' | 'low-obfuscation' | 'medium-obfuscation' | 'high-obfuscation';

export type RenamePropertiesMode = 'safe' | 'unsafe';

export type StringArrayIndexesType = 'hexadecimal-number' | 'hexadecimal-numeric-string';

export type StringArrayWrappersType = 'variable' | 'function';

export interface Options {
  compact?: boolean;
  controlFlowFlattening?: boolean;
  controlFlowFlatteningThreshold?: number;
  deadCodeInjection?: boolean;
  deadCodeInjectionThreshold?: number;
  debugProtection?: boolean;
  debugProtectionInterval?: number;
  disableConsoleOutput?: boolean;
  domainLock?: string[];
  domainLockRedirectUrl?: string;
  forceTransformStrings?: string[];
  identifierNamesCache?: Record<string, unknown> | null;
  identifierNamesGenerator?: IdentifierNamesGenerator;
  identifiersDictionary?: string[];
  identifiersPrefix?: string;
  ignoreImports?: boolean;
  log?: boolean;
  numbersToExpressions?: boolean;
  optionsPreset?: OptionsPreset;
  renameGlobals?: boolean;
  renameProperties?: boolean;
  renamePropertiesMode?: RenamePropertiesMode;
  reservedNames?: string[];
  reservedStrings?: string[];
  seed?: number;
  selfDefending?: boolean;
  simplify?: boolean;
  sourceMap?: boolean;
  sourceMapBaseUrl?: string;
  sourceMapFileName?: string;
  sourceMapMode?: SourceMapMode;
  sourceMapSourcesMode?: SourceMapSourcesMode;
  splitStrings?: boolean;
  splitStringsChunkLength?: number;
  stringArray?: boolean;
  stringArrayCallsTransform?: boolean;
  stringArrayCallsTransformThreshold?: number;
  stringArrayEncoding?: StringArrayEncoding[];
  stringArrayIndexesType?: StringArrayIndexesType[];
  stringArrayIndexShift?: boolean;
  stringArrayRotate?: boolean;
  stringArrayShuffle?: boolean;
  stringArrayWrappersCount?: number;
  stringArrayWrappersChainedCalls?: boolean;
  stringArrayWrappersParametersMaxCount?: number;
  stringArrayWrappersType?: StringArrayWrappersType;
  stringArrayThreshold?: number;
  target?: Target;
  transformObjectKeys?: boolean;
  unicodeEscapeSequence?: boolean;
}

/** Result of a single obfuscation, matching upstream `ObfuscationResult`. */
export class ObfuscationResult {
  /** Returns the obfuscated source code. */
  getObfuscatedCode(): string;
  /** Returns the source map as a JSON string, or empty string when none. */
  getSourceMap(): string;
  /** Returns the identifier names cache (plain object). */
  getIdentifierNamesCache(): Record<string, unknown>;
  /** Equivalent to `getObfuscatedCode()`. */
  toString(): string;
}

/** Obfuscate a single source string. */
export function obfuscate(sourceCode: string, options?: Options): ObfuscationResult;

/** Obfuscate a map of `{ key: source }`, returning a map of `{ key: ObfuscationResult }`. */
export function obfuscateMultiple(
  sources: Record<string, string>,
  options?: Options,
): Record<string, ObfuscationResult>;

declare const _default: {
  obfuscate: typeof obfuscate;
  obfuscateMultiple: typeof obfuscateMultiple;
  ObfuscationResult: typeof ObfuscationResult;
};
export default _default;
