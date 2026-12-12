@tool
class_name SKEnvironment
extends Resource

@export var background_color := Color.BLACK
@export_range(0.0, 10000000.0, 1.0, "or_greater") var background_intensity := 38400.0
@export var ibl_uid := ""
@export_file("*.ktx") var ibl_ktx := ""
@export_file("*.ktx") var skybox_ktx := ""
@export_range(0.0, 10000000.0, 1.0, "or_greater") var ibl_intensity := 90000.0
@export var skybox_visible := false
@export var rotation := Vector3.ZERO


func manifest(files_to_copy: Dictionary) -> Array:
	var out := []
	if ibl_uid != "":
		out.append({
			"id": "environment",
			"uuid": SKUtil.uuid_from("environment/" + ibl_uid),
			"source": {"type": "custom", "uid": ibl_uid},
			"lights": true,
			"visible": skybox_visible,
			"opacity": 1,
			"intensity": ibl_intensity,
			"rotation": SKUtil.vec3(rotation),
		})
		if ibl_ktx != "":
			files_to_copy["assets/ibl/%s_ibl.ktx" % ibl_uid] = ibl_ktx
		if skybox_ktx != "":
			files_to_copy["assets/ibl/%s_skybox.ktx" % ibl_uid] = skybox_ktx
	out.append({
		"id": "background",
		"uuid": SKUtil.uuid_from("environment/background"),
		"source": {"type": "color", "color": SKUtil.rgb(background_color)},
		"lights": false,
		"visible": true,
		"opacity": 1,
		"intensity": background_intensity,
		"rotation": [0, 0, 0],
	})
	return out
