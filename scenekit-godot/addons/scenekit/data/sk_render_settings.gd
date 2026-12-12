@tool
class_name SKRenderSettings
extends SKParamResource

const QUALITY: PackedStringArray = ["LOW", "MEDIUM", "HIGH", "ULTRA"]

static var _schema_cache: SKSchema


static func schema() -> SKSchema:
	if _schema_cache != null:
		return _schema_cache
	var s := SKSchema.new()
	s.opt("antiAliasing", ["FXAA", "NONE"], "FXAA").opt("dithering", ["TEMPORAL", "NONE"], "TEMPORAL").b("postProcessing", true).b("shadowingEnabled", true).opt("shadowType", ["PCF", "VSM", "PCSS"], "PCF")
	s.b("bloom/enabled", false).f("bloom/strength", 0.5).i("bloom/resolution", 384, "16,2048,1").i("bloom/levels", 6, "1,12,1").b("bloom/threshold", true).f("bloom/highlight", 1000.0)
	s.opt("bloom/quality", QUALITY, "MEDIUM").b("bloom/lensFlare", false)
	s.b("fog/enabled", false).f("fog/distance", 0.0).f("fog/maximumOpacity", 1.0).f("fog/height", 0.0).f("fog/heightFalloff", 1.0).f("fog/density", 0.1).b("fog/fogColorFromIbl", false).color("fog/color")
	s.b("vignette/enabled", false).f("vignette/midPoint", 0.5).f("vignette/roundness", 0.5).f("vignette/feather", 0.5).color("vignette/color", Color.BLACK)
	s.opt("toneMapping/operator", ["ACES", "ACES_LEGACY", "FILMIC", "LINEAR", "PBR_NEUTRAL", "AGX", "GENERIC"], "ACES").f("toneMapping/exposure", 0.0).b("toneMapping/luminanceScaling", false)
	s.b("toneMapping/gamutMapping", false).f("toneMapping/saturation", 1.0)
	s.b("ssao/enabled", false).f("ssao/radius", 0.3).f("ssao/power", 1.0).f("ssao/bias", 0.0005).f("ssao/intensity", 1.0).opt("ssao/quality", QUALITY, "LOW").f("ssao/resolution", 0.5)
	s.b("depthOfField/enabled", false).f("depthOfField/cocScale", 10.0).f("depthOfField/cocAspectRatio", 1.0).f("depthOfField/maxApertureDiameter", 1.0)
	s.opt("depthOfField/filter", ["MEDIAN", "BOX", "NONE"], "MEDIAN").b("depthOfField/nativeResolution", true).f("depthOfField/maxForegroundCoc", 32.0).f("depthOfField/maxBackgroundCoc", 32.0)
	s.i("depthOfField/foregroundRingCount", 0, "0,32,1").i("depthOfField/backgroundRingCount", 0, "0,32,1").i("depthOfField/fastGatherRingCount", 0, "0,32,1")
	s.b("screenSpaceReflections/enabled", false).f("screenSpaceReflections/thickness", 0.1).f("screenSpaceReflections/bias", 0.01).f("screenSpaceReflections/maxDistance", 3.0).f("screenSpaceReflections/stride", 2.0)
	s.b("msaa/enabled", false).i("msaa/sampleCount", 4, "1,8,1").b("taa/enabled", false).f("taa/feedback", 0.12).f("taa/filterWidth", 1.0).f("taa/sharpness", 0.0)
	_schema_cache = s
	return s


func _schema() -> SKSchema:
	return schema()


func _all() -> SKSchema:
	return schema()


func manifest() -> Dictionary:
	var out := schema().nested(_vals_with_defaults())
	if is_equal_approx(float(_vals.get("toneMapping/saturation", 1.0)), 1.0):
		out["toneMapping"].erase("saturation")
	out["qualityPreset"] = "CUSTOM"
	out["vsmShadowOptions"] = {"anisotropy": 0, "mipmapping": false, "msaaSamples": 1, "highPrecision": false, "minVarianceScale": 0.5, "lightBleedReduction": 0.15}
	out["softShadowOptions"] = {"penumbraScale": 1, "penumbraRatioScale": 1}
	out["dynamicResolution"] = {"enabled": false, "minScale": 0.5, "maxScale": 1, "quality": "LOW"}
	return out


func _vals_with_defaults() -> Dictionary:
	return _vals
