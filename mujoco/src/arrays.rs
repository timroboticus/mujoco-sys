// Written by scripts/generate.py. Don't edit.
#![allow(clippy::missing_safety_doc, clippy::unnecessary_cast, non_snake_case)]

use std::ffi::c_char;

use crate::{Data, Model, slice, slice_mut, sys};

/// Every array of a model: its name, what it has rows for, and how many numbers a row has (0 if the model says so).
pub const MODEL_ARRAYS: &[(&str, &str, usize)] = &[
    ("qpos0", "nq", 1),
    ("qpos_spring", "nq", 1),
    ("body_parentid", "nbody", 1),
    ("body_rootid", "nbody", 1),
    ("body_weldid", "nbody", 1),
    ("body_mocapid", "nbody", 1),
    ("body_jntnum", "nbody", 1),
    ("body_jntadr", "nbody", 1),
    ("body_dofnum", "nbody", 1),
    ("body_dofadr", "nbody", 1),
    ("body_treeid", "nbody", 1),
    ("body_geomnum", "nbody", 1),
    ("body_geomadr", "nbody", 1),
    ("body_simple", "nbody", 1),
    ("body_sameframe", "nbody", 1),
    ("body_pos", "nbody", 3),
    ("body_quat", "nbody", 4),
    ("body_ipos", "nbody", 3),
    ("body_iquat", "nbody", 4),
    ("body_mass", "nbody", 1),
    ("body_subtreemass", "nbody", 1),
    ("body_inertia", "nbody", 3),
    ("body_invweight0", "nbody", 2),
    ("body_gravcomp", "nbody", 1),
    ("body_margin", "nbody", 1),
    ("body_user", "nbody", 0),
    ("body_plugin", "nbody", 1),
    ("body_contype", "nbody", 1),
    ("body_conaffinity", "nbody", 1),
    ("body_bvhadr", "nbody", 1),
    ("body_bvhnum", "nbody", 1),
    ("bvh_depth", "nbvh", 1),
    ("bvh_child", "nbvh", 2),
    ("bvh_nodeid", "nbvh", 1),
    ("bvh_aabb", "nbvhstatic", 6),
    ("oct_depth", "noct", 1),
    ("oct_child", "noct", 8),
    ("oct_aabb", "noct", 6),
    ("oct_coeff", "noct", 8),
    ("jnt_type", "njnt", 1),
    ("jnt_qposadr", "njnt", 1),
    ("jnt_dofadr", "njnt", 1),
    ("jnt_bodyid", "njnt", 1),
    ("jnt_actuatorid", "njnt", 1),
    ("jnt_group", "njnt", 1),
    ("jnt_plasticadr", "njnt", 1),
    ("jnt_limited", "njnt", 1),
    ("jnt_actfrclimited", "njnt", 1),
    ("jnt_actgravcomp", "njnt", 1),
    ("jnt_solref", "njnt", 2),
    ("jnt_solimp", "njnt", 5),
    ("jnt_pos", "njnt", 3),
    ("jnt_axis", "njnt", 3),
    ("jnt_stiffness", "njnt", 1),
    ("jnt_stiffnesspoly", "njnt", 2),
    ("jnt_springyield", "njnt", 1),
    ("jnt_range", "njnt", 2),
    ("jnt_actfrcrange", "njnt", 2),
    ("jnt_margin", "njnt", 1),
    ("jnt_user", "njnt", 0),
    ("dof_bodyid", "nv", 1),
    ("dof_jntid", "nv", 1),
    ("dof_parentid", "nv", 1),
    ("dof_treeid", "nv", 1),
    ("dof_Madr", "nv", 1),
    ("dof_simplenum", "nv", 1),
    ("dof_solref", "nv", 2),
    ("dof_solimp", "nv", 5),
    ("dof_frictionloss", "nv", 1),
    ("dof_armature", "nv", 1),
    ("dof_damping", "nv", 1),
    ("dof_dampingpoly", "nv", 2),
    ("dof_invweight0", "nv", 1),
    ("dof_M0", "nv", 1),
    ("dof_length", "nv", 1),
    ("tree_bodyadr", "ntree", 1),
    ("tree_bodynum", "ntree", 1),
    ("tree_dofadr", "ntree", 1),
    ("tree_dofnum", "ntree", 1),
    ("tree_sleep_policy", "ntree", 1),
    ("geom_type", "ngeom", 1),
    ("geom_contype", "ngeom", 1),
    ("geom_conaffinity", "ngeom", 1),
    ("geom_condim", "ngeom", 1),
    ("geom_bodyid", "ngeom", 1),
    ("geom_dataid", "ngeom", 1),
    ("geom_matid", "ngeom", 1),
    ("geom_group", "ngeom", 1),
    ("geom_priority", "ngeom", 1),
    ("geom_plugin", "ngeom", 1),
    ("geom_sameframe", "ngeom", 1),
    ("geom_castshadow", "ngeom", 1),
    ("geom_solref", "ngeom", 2),
    ("geom_solimp", "ngeom", 5),
    ("geom_size", "ngeom", 3),
    ("geom_aabb", "ngeom", 6),
    ("geom_rbound", "ngeom", 1),
    ("geom_pos", "ngeom", 3),
    ("geom_quat", "ngeom", 4),
    ("geom_friction", "ngeom", 3),
    ("geom_margin", "ngeom", 1),
    ("geom_gap", "ngeom", 1),
    ("geom_surfacevel", "ngeom", 6),
    ("geom_adhesion", "ngeom", 1),
    ("geom_fluid", "ngeom", 12),
    ("geom_user", "ngeom", 0),
    ("geom_rgba", "ngeom", 4),
    ("site_type", "nsite", 1),
    ("site_bodyid", "nsite", 1),
    ("site_dataid", "nsite", 1),
    ("site_matid", "nsite", 1),
    ("site_group", "nsite", 1),
    ("site_sameframe", "nsite", 1),
    ("site_size", "nsite", 3),
    ("site_pos", "nsite", 3),
    ("site_quat", "nsite", 4),
    ("site_user", "nsite", 0),
    ("site_rgba", "nsite", 4),
    ("cam_mode", "ncam", 1),
    ("cam_bodyid", "ncam", 1),
    ("cam_targetbodyid", "ncam", 1),
    ("cam_pos", "ncam", 3),
    ("cam_quat", "ncam", 4),
    ("cam_poscom0", "ncam", 3),
    ("cam_pos0", "ncam", 3),
    ("cam_mat0", "ncam", 9),
    ("cam_projection", "ncam", 1),
    ("cam_fovy", "ncam", 1),
    ("cam_ipd", "ncam", 1),
    ("cam_resolution", "ncam", 2),
    ("cam_output", "ncam", 1),
    ("cam_sensorsize", "ncam", 2),
    ("cam_intrinsic", "ncam", 4),
    ("cam_distortion", "ncam", 8),
    ("cam_user", "ncam", 0),
    ("light_mode", "nlight", 1),
    ("light_bodyid", "nlight", 1),
    ("light_targetbodyid", "nlight", 1),
    ("light_type", "nlight", 1),
    ("light_texid", "nlight", 1),
    ("light_castshadow", "nlight", 1),
    ("light_bulbradius", "nlight", 1),
    ("light_intensity", "nlight", 1),
    ("light_range", "nlight", 1),
    ("light_active", "nlight", 1),
    ("light_pos", "nlight", 3),
    ("light_dir", "nlight", 3),
    ("light_poscom0", "nlight", 3),
    ("light_pos0", "nlight", 3),
    ("light_dir0", "nlight", 3),
    ("light_attenuation", "nlight", 3),
    ("light_cutoff", "nlight", 1),
    ("light_softness", "nlight", 1),
    ("light_exponent", "nlight", 1),
    ("light_ambient", "nlight", 3),
    ("light_diffuse", "nlight", 3),
    ("light_specular", "nlight", 3),
    ("flex_contype", "nflex", 1),
    ("flex_conaffinity", "nflex", 1),
    ("flex_condim", "nflex", 1),
    ("flex_priority", "nflex", 1),
    ("flex_solref", "nflex", 2),
    ("flex_solimp", "nflex", 5),
    ("flex_friction", "nflex", 3),
    ("flex_margin", "nflex", 1),
    ("flex_gap", "nflex", 1),
    ("flex_selfcollide", "nflex", 1),
    ("flex_activelayers", "nflex", 1),
    ("flex_adhesion", "nflex", 1),
    ("flex_adhesionside", "nflex", 1),
    ("flex_ipc", "nflex", 1),
    ("flex_dim", "nflex", 1),
    ("flex_matid", "nflexelem", 1),
    ("flex_group", "nflex", 1),
    ("flex_interp", "nflex", 1),
    ("flex_cellnum", "nflex", 3),
    ("flex_celladr", "nflex", 1),
    ("flex_cagevertadr", "nflex", 1),
    ("flex_nodeadr", "nflex", 1),
    ("flex_nodenum", "nflex", 1),
    ("flex_vertadr", "nflex", 1),
    ("flex_vertnum", "nflex", 1),
    ("flex_edgeadr", "nflex", 1),
    ("flex_edgenum", "nflex", 1),
    ("flex_elemadr", "nflex", 1),
    ("flex_elemnum", "nflex", 1),
    ("flex_elemdataadr", "nflex", 1),
    ("flex_stiffnessadr", "nflex", 1),
    ("flex_elemedgeadr", "nflex", 1),
    ("flex_bendingadr", "nflex", 1),
    ("flex_plasticadr", "nflex", 1),
    ("flex_plasticmode", "nflex", 1),
    ("flex_shellnum", "nflex", 1),
    ("flex_shelldataadr", "nflex", 1),
    ("flex_texcoordadr", "nflex", 1),
    ("flex_nodebodyid", "nflexnode", 1),
    ("flex_vertbodyid", "nflexvert", 1),
    ("flex_vertcell", "nflexvert", 1),
    ("flex_cellempty", "nflexcell", 1),
    ("flex_cagediag", "nflexcell", 1),
    ("flex_vertnode", "nflexcagevert", 4),
    ("flex_vertweight", "nflexcagevert", 4),
    ("flex_edge", "nflexedge", 2),
    ("flex_edgeflap", "nflexedge", 2),
    ("flex_elem", "nflexelemdata", 1),
    ("flex_elemtexcoord", "nflexelemdata", 1),
    ("flex_elemedge", "nflexelemedge", 1),
    ("flex_elemlayer", "nflexelem", 1),
    ("flex_shell", "nflexshelldata", 1),
    ("flex_vert", "nflexvert", 3),
    ("flex_vert0", "nflexvert", 3),
    ("flex_node", "nflexnode", 3),
    ("flex_node0", "nflexnode", 3),
    ("flexedge_length0", "nflexedge", 1),
    ("flexedge_invweight0", "nflexedge", 1),
    ("flexvert_weight0", "nflexvert", 1),
    ("flexelem_weight0", "nflexelem", 1),
    ("flex_radius", "nflex", 1),
    ("flex_size", "nflex", 3),
    ("flex_stiffness", "nflexstiffness", 1),
    ("flex_bending", "nflexbending", 1),
    ("efmC_perm", "nefmCvert", 1),
    ("flex_damping", "nflex", 1),
    ("flex_yield", "nflex", 2),
    ("flex_edgestiffness", "nflex", 1),
    ("flex_edgedamping", "nflex", 1),
    ("flex_edgeequality", "nflex", 1),
    ("flex_rigid", "nflex", 1),
    ("flexedge_rigid", "nflexedge", 1),
    ("flex_centered", "nflex", 1),
    ("flex_flatskin", "nflex", 1),
    ("flex_bvhadr", "nflex", 1),
    ("flex_bvhnum", "nflex", 1),
    ("flexedge_J_rownnz", "nflexedge", 1),
    ("flexedge_J_rowadr", "nflexedge", 1),
    ("flexedge_J_colind", "nJfe", 1),
    ("flex_rgba", "nflex", 4),
    ("flex_texcoord", "nflextexcoord", 2),
    ("mesh_vertadr", "nmesh", 1),
    ("mesh_vertnum", "nmesh", 1),
    ("mesh_faceadr", "nmesh", 1),
    ("mesh_facenum", "nmesh", 1),
    ("mesh_bvhadr", "nmesh", 1),
    ("mesh_bvhnum", "nmesh", 1),
    ("mesh_octadr", "nmesh", 1),
    ("mesh_octnum", "nmesh", 1),
    ("mesh_normaladr", "nmesh", 1),
    ("mesh_normalnum", "nmesh", 1),
    ("mesh_texcoordadr", "nmesh", 1),
    ("mesh_texcoordnum", "nmesh", 1),
    ("mesh_graphadr", "nmesh", 1),
    ("mesh_hullvertadr", "nmesh", 1),
    ("mesh_extrema", "nmesh", 27),
    ("mesh_vert", "nmeshvert", 3),
    ("mesh_normal", "nmeshnormal", 3),
    ("mesh_texcoord", "nmeshtexcoord", 2),
    ("mesh_face", "nmeshface", 3),
    ("mesh_facenormal", "nmeshface", 3),
    ("mesh_facetexcoord", "nmeshface", 3),
    ("mesh_graph", "nmeshgraph", 1),
    ("mesh_hullblk", "nmeshhullvert", 2),
    ("mesh_hulledge_vert", "nmeshhullblk", 12),
    ("mesh_hulledge_id", "nmeshhullblk", 4),
    ("mesh_scale", "nmesh", 3),
    ("mesh_pos", "nmesh", 3),
    ("mesh_quat", "nmesh", 4),
    ("mesh_pathadr", "nmesh", 1),
    ("mesh_polynum", "nmesh", 1),
    ("mesh_polyadr", "nmesh", 1),
    ("mesh_polynormal", "nmeshpoly", 3),
    ("mesh_polyvertadr", "nmeshpoly", 1),
    ("mesh_polyvertnum", "nmeshpoly", 1),
    ("mesh_polyvert", "nmeshpolyvert", 1),
    ("mesh_polymapadr", "nmeshvert", 1),
    ("mesh_polymapnum", "nmeshvert", 1),
    ("mesh_polymap", "nmeshpolymap", 1),
    ("skin_matid", "nskin", 1),
    ("skin_group", "nskin", 1),
    ("skin_rgba", "nskin", 4),
    ("skin_inflate", "nskin", 1),
    ("skin_vertadr", "nskin", 1),
    ("skin_vertnum", "nskin", 1),
    ("skin_texcoordadr", "nskin", 1),
    ("skin_faceadr", "nskin", 1),
    ("skin_facenum", "nskin", 1),
    ("skin_boneadr", "nskin", 1),
    ("skin_bonenum", "nskin", 1),
    ("skin_vert", "nskinvert", 3),
    ("skin_texcoord", "nskintexvert", 2),
    ("skin_face", "nskinface", 3),
    ("skin_bonevertadr", "nskinbone", 1),
    ("skin_bonevertnum", "nskinbone", 1),
    ("skin_bonebindpos", "nskinbone", 3),
    ("skin_bonebindquat", "nskinbone", 4),
    ("skin_bonebodyid", "nskinbone", 1),
    ("skin_bonevertid", "nskinbonevert", 1),
    ("skin_bonevertweight", "nskinbonevert", 1),
    ("skin_pathadr", "nskin", 1),
    ("hfield_size", "nhfield", 4),
    ("hfield_nrow", "nhfield", 1),
    ("hfield_ncol", "nhfield", 1),
    ("hfield_adr", "nhfield", 1),
    ("hfield_data", "nhfielddata", 1),
    ("hfield_pathadr", "nhfield", 1),
    ("tex_type", "ntex", 1),
    ("tex_colorspace", "ntex", 1),
    ("tex_height", "ntex", 1),
    ("tex_width", "ntex", 1),
    ("tex_nchannel", "ntex", 1),
    ("tex_adr", "ntex", 1),
    ("tex_data", "ntexdata", 1),
    ("tex_pathadr", "ntex", 1),
    ("tex_contenttypeadr", "ntex", 1),
    ("mat_texid", "nmat", sys::mjNTEXROLE as usize),
    ("mat_texuniform", "nmat", 1),
    ("mat_texrepeat", "nmat", 2),
    ("mat_emission", "nmat", 1),
    ("mat_specular", "nmat", 1),
    ("mat_shininess", "nmat", 1),
    ("mat_reflectance", "nmat", 1),
    ("mat_metallic", "nmat", 1),
    ("mat_roughness", "nmat", 1),
    ("mat_rgba", "nmat", 4),
    ("pair_dim", "npair", 1),
    ("pair_geom1", "npair", 1),
    ("pair_geom2", "npair", 1),
    ("pair_signature", "npair", 1),
    ("pair_solref", "npair", 2),
    ("pair_solreffriction", "npair", 2),
    ("pair_solimp", "npair", 5),
    ("pair_margin", "npair", 1),
    ("pair_gap", "npair", 1),
    ("pair_adhesion", "npair", 1),
    ("pair_friction", "npair", 5),
    ("exclude_signature", "nexclude", 1),
    ("eq_type", "neq", 1),
    ("eq_obj1id", "neq", 1),
    ("eq_obj2id", "neq", 1),
    ("eq_objtype", "neq", 1),
    ("eq_active0", "neq", 1),
    ("eq_solref", "neq", 2),
    ("eq_solimp", "neq", 5),
    ("eq_data", "neq", 12),
    ("tendon_type", "ntendon", 1),
    ("tendon_tensionref", "ntendon", 1),
    ("tendon_adr", "ntendon", 1),
    ("tendon_num", "ntendon", 1),
    ("tendon_capadr", "ntendon", 1),
    ("tendon_capnum", "ntendon", 1),
    ("tendon_slipadr", "ntendon", 1),
    ("tendon_matid", "ntendon", 1),
    ("tendon_actuatorid", "ntendon", 1),
    ("tendon_group", "ntendon", 1),
    ("tendon_plasticadr", "ntendon", 1),
    ("tendon_treenum", "ntendon", 1),
    ("tendon_treeid", "ntendon", 2),
    ("ten_J_rownnz", "ntendon", 1),
    ("ten_J_rowadr", "ntendon", 1),
    ("ten_J_colind", "nJten", 1),
    ("tendon_limited", "ntendon", 1),
    ("tendon_actfrclimited", "ntendon", 1),
    ("tendon_width", "ntendon", 1),
    ("tendon_solref_lim", "ntendon", 2),
    ("tendon_solimp_lim", "ntendon", 5),
    ("tendon_solref_fri", "ntendon", 2),
    ("tendon_solimp_fri", "ntendon", 5),
    ("tendon_range", "ntendon", 2),
    ("tendon_actfrcrange", "ntendon", 2),
    ("tendon_margin", "ntendon", 1),
    ("tendon_stiffness", "ntendon", 1),
    ("tendon_stiffnesspoly", "ntendon", 2),
    ("tendon_damping", "ntendon", 1),
    ("tendon_dampingpoly", "ntendon", 2),
    ("tendon_armature", "ntendon", 1),
    ("tendon_frictionloss", "ntendon", 1),
    ("tendon_lengthspring", "ntendon", 2),
    ("tendon_springyield", "ntendon", 1),
    ("tendon_length0", "ntendon", 1),
    ("tendon_invweight0", "ntendon", 1),
    ("tendon_user", "ntendon", 0),
    ("tendon_rgba", "ntendon", 4),
    ("wrap_type", "nwrap", 1),
    ("wrap_objid", "nwrap", 1),
    ("wrap_prm", "nwrap", 1),
    ("wrap_capstan", "nwrap", 1),
    ("cap_tendonid", "ncap", 1),
    ("actuator_trntype", "nactuator", 1),
    ("actuator_dyntype", "nactuator", 1),
    ("actuator_gaintype", "nactuator", 1),
    ("actuator_biastype", "nactuator", 1),
    ("actuator_ctrladr", "nactuator", 1),
    ("actuator_ctrlnum", "nactuator", 1),
    ("actuator_ctrlspec", "nactuator", 1),
    ("actuator_outadr", "nactuator", 1),
    ("actuator_outnum", "nactuator", 1),
    ("actuator_actadr", "nactuator", 1),
    ("actuator_actnum", "nactuator", 1),
    ("actuator_trnid", "nactuator", 2),
    ("actuator_cranklength", "nactuator", 1),
    ("actuator_dynprm", "nactuator", 10),
    ("actuator_gainprm", "nactuator", 10),
    ("actuator_biasprm", "nactuator", 10),
    ("actuator_actlimited", "nactuator", 1),
    ("actuator_actrange", "nactuator", 2),
    ("actuator_actearly", "nactuator", 1),
    ("actuator_history", "nactuator", 2),
    ("actuator_historyadr", "nactuator", 1),
    ("actuator_delay", "nactuator", 1),
    ("actuator_damping", "nactuator", 1),
    ("actuator_dampingpoly", "nactuator", 2),
    ("actuator_armature", "nactuator", 1),
    ("actuator_group", "nactuator", 1),
    ("actuator_user", "nactuator", 0),
    ("actuator_plugin", "nactuator", 1),
    ("actuator_forcelimited", "nactuator", 1),
    ("actuator_forcerange", "nactuator", 2),
    ("actuator_ctrllimited", "nu", 1),
    ("actuator_ctrlrange", "nu", 2),
    ("actuator_gear", "nout", 6),
    ("actuator_acc0", "nout", 1),
    ("actuator_length0", "nout", 1),
    ("actuator_lengthrange", "nout", 2),
    ("sensor_type", "nsensor", 1),
    ("sensor_datatype", "nsensor", 1),
    ("sensor_needstage", "nsensor", 1),
    ("sensor_objtype", "nsensor", 1),
    ("sensor_objid", "nsensor", 1),
    ("sensor_reftype", "nsensor", 1),
    ("sensor_refid", "nsensor", 1),
    ("sensor_intprm", "nsensor", 3),
    ("sensor_dim", "nsensor", 1),
    ("sensor_adr", "nsensor", 1),
    ("sensor_cutoff", "nsensor", 1),
    ("sensor_noise", "nsensor", 1),
    ("sensor_history", "nsensor", 2),
    ("sensor_historyadr", "nsensor", 1),
    ("sensor_delay", "nsensor", 1),
    ("sensor_interval", "nsensor", 2),
    ("sensor_user", "nsensor", 0),
    ("sensor_plugin", "nsensor", 1),
    ("plugin", "nplugin", 1),
    ("plugin_stateadr", "nplugin", 1),
    ("plugin_statenum", "nplugin", 1),
    ("plugin_attr", "npluginattr", 1),
    ("plugin_attradr", "nplugin", 1),
    ("numeric_adr", "nnumeric", 1),
    ("numeric_size", "nnumeric", 1),
    ("numeric_data", "nnumericdata", 1),
    ("text_adr", "ntext", 1),
    ("text_size", "ntext", 1),
    ("text_data", "ntextdata", 1),
    ("tuple_adr", "ntuple", 1),
    ("tuple_size", "ntuple", 1),
    ("tuple_objtype", "ntupledata", 1),
    ("tuple_objid", "ntupledata", 1),
    ("tuple_objprm", "ntupledata", 1),
    ("key_time", "nkey", 1),
    ("key_qpos", "nkey", 0),
    ("key_qvel", "nkey", 0),
    ("key_act", "nkey", 0),
    ("key_mpos", "nkey", 0),
    ("key_mquat", "nkey", 0),
    ("key_ctrl", "nkey", 0),
    ("key_plastic", "nkey", 0),
    ("name_bodyadr", "nbody", 1),
    ("name_jntadr", "njnt", 1),
    ("name_geomadr", "ngeom", 1),
    ("name_siteadr", "nsite", 1),
    ("name_camadr", "ncam", 1),
    ("name_lightadr", "nlight", 1),
    ("name_flexadr", "nflex", 1),
    ("name_meshadr", "nmesh", 1),
    ("name_skinadr", "nskin", 1),
    ("name_hfieldadr", "nhfield", 1),
    ("name_texadr", "ntex", 1),
    ("name_matadr", "nmat", 1),
    ("name_pairadr", "npair", 1),
    ("name_excludeadr", "nexclude", 1),
    ("name_eqadr", "neq", 1),
    ("name_tendonadr", "ntendon", 1),
    ("name_actuatoradr", "nactuator", 1),
    ("name_sensoradr", "nsensor", 1),
    ("name_numericadr", "nnumeric", 1),
    ("name_textadr", "ntext", 1),
    ("name_tupleadr", "ntuple", 1),
    ("name_keyadr", "nkey", 1),
    ("name_pluginadr", "nplugin", 1),
    ("names", "nnames", 1),
    ("names_map", "nnames_map", 1),
    ("paths", "npaths", 1),
    ("B_rownnz", "nbody", 1),
    ("B_rowadr", "nbody", 1),
    ("B_colind", "nB", 1),
    ("M_rownnz", "nv", 1),
    ("M_rowadr", "nv", 1),
    ("M_colind", "nC", 1),
    ("mapM2M", "nC", 1),
    ("D_rownnz", "nv", 1),
    ("D_rowadr", "nv", 1),
    ("D_diag", "nv", 1),
    ("D_colind", "nD", 1),
    ("mapM2D", "nD", 1),
    ("mapD2M", "nC", 1),
];

impl Model {
    /// Every count that an array's length or place depends on.
    pub(crate) fn sizes(&self) -> [i64; 102] {
        let model = self.raw();
        [
            model.nq as i64,
            model.nv as i64,
            model.nu as i64,
            model.nactuator as i64,
            model.nout as i64,
            model.na as i64,
            model.nbody as i64,
            model.nbvh as i64,
            model.nbvhstatic as i64,
            model.nbvhdynamic as i64,
            model.noct as i64,
            model.njnt as i64,
            model.ntree as i64,
            model.nM as i64,
            model.nB as i64,
            model.nC as i64,
            model.nD as i64,
            model.ngeom as i64,
            model.nsite as i64,
            model.ncam as i64,
            model.nlight as i64,
            model.nflex as i64,
            model.nflexnode as i64,
            model.nflexvert as i64,
            model.nflexedge as i64,
            model.nflexelem as i64,
            model.nflexelemdata as i64,
            model.nflexstiffness as i64,
            model.nflexbending as i64,
            model.nefmCvert as i64,
            model.nflexelemedge as i64,
            model.nflexshelldata as i64,
            model.nflexcell as i64,
            model.nflexcagevert as i64,
            model.nflextexcoord as i64,
            model.nJfe as i64,
            model.nmesh as i64,
            model.nmeshvert as i64,
            model.nmeshnormal as i64,
            model.nmeshtexcoord as i64,
            model.nmeshface as i64,
            model.nmeshgraph as i64,
            model.nmeshhullvert as i64,
            model.nmeshhullblk as i64,
            model.nmeshpoly as i64,
            model.nmeshpolyvert as i64,
            model.nmeshpolymap as i64,
            model.nskin as i64,
            model.nskinvert as i64,
            model.nskintexvert as i64,
            model.nskinface as i64,
            model.nskinbone as i64,
            model.nskinbonevert as i64,
            model.nhfield as i64,
            model.nhfielddata as i64,
            model.ntex as i64,
            model.ntexdata as i64,
            model.nmat as i64,
            model.npair as i64,
            model.nexclude as i64,
            model.neq as i64,
            model.ntendon as i64,
            model.nJten as i64,
            model.nwrap as i64,
            model.ncap as i64,
            model.nJtenslip as i64,
            model.nsensor as i64,
            model.nnumeric as i64,
            model.nnumericdata as i64,
            model.ntext as i64,
            model.ntextdata as i64,
            model.ntuple as i64,
            model.ntupledata as i64,
            model.nkey as i64,
            model.nmocap as i64,
            model.nplugin as i64,
            model.npluginattr as i64,
            model.nuser_body as i64,
            model.nuser_jnt as i64,
            model.nuser_geom as i64,
            model.nuser_site as i64,
            model.nuser_cam as i64,
            model.nuser_tendon as i64,
            model.nuser_actuator as i64,
            model.nuser_sensor as i64,
            model.nnames as i64,
            model.npaths as i64,
            model.nplastic as i64,
            model.nnames_map as i64,
            model.nJmom as i64,
            model.ngravcomp as i64,
            model.nemax as i64,
            model.njmax as i64,
            model.nconmax as i64,
            model.npolygonmax as i64,
            model.nmeshdegmax as i64,
            model.nuserdata as i64,
            model.nsensordata as i64,
            model.npluginstate as i64,
            model.nhistory as i64,
            model.narena as i64,
            model.nbuffer as i64,
        ]
    }
    pub fn nq(&self) -> usize {
        self.raw().nq as usize
    }
    pub fn nv(&self) -> usize {
        self.raw().nv as usize
    }
    pub fn nu(&self) -> usize {
        self.raw().nu as usize
    }
    pub fn nactuator(&self) -> usize {
        self.raw().nactuator as usize
    }
    pub fn nout(&self) -> usize {
        self.raw().nout as usize
    }
    pub fn na(&self) -> usize {
        self.raw().na as usize
    }
    pub fn nbody(&self) -> usize {
        self.raw().nbody as usize
    }
    pub fn nbvh(&self) -> usize {
        self.raw().nbvh as usize
    }
    pub fn nbvhstatic(&self) -> usize {
        self.raw().nbvhstatic as usize
    }
    pub fn nbvhdynamic(&self) -> usize {
        self.raw().nbvhdynamic as usize
    }
    pub fn noct(&self) -> usize {
        self.raw().noct as usize
    }
    pub fn njnt(&self) -> usize {
        self.raw().njnt as usize
    }
    pub fn ntree(&self) -> usize {
        self.raw().ntree as usize
    }
    pub fn nM(&self) -> usize {
        self.raw().nM as usize
    }
    pub fn nB(&self) -> usize {
        self.raw().nB as usize
    }
    pub fn nC(&self) -> usize {
        self.raw().nC as usize
    }
    pub fn nD(&self) -> usize {
        self.raw().nD as usize
    }
    pub fn ngeom(&self) -> usize {
        self.raw().ngeom as usize
    }
    pub fn nsite(&self) -> usize {
        self.raw().nsite as usize
    }
    pub fn ncam(&self) -> usize {
        self.raw().ncam as usize
    }
    pub fn nlight(&self) -> usize {
        self.raw().nlight as usize
    }
    pub fn nflex(&self) -> usize {
        self.raw().nflex as usize
    }
    pub fn nflexnode(&self) -> usize {
        self.raw().nflexnode as usize
    }
    pub fn nflexvert(&self) -> usize {
        self.raw().nflexvert as usize
    }
    pub fn nflexedge(&self) -> usize {
        self.raw().nflexedge as usize
    }
    pub fn nflexelem(&self) -> usize {
        self.raw().nflexelem as usize
    }
    pub fn nflexelemdata(&self) -> usize {
        self.raw().nflexelemdata as usize
    }
    pub fn nflexstiffness(&self) -> usize {
        self.raw().nflexstiffness as usize
    }
    pub fn nflexbending(&self) -> usize {
        self.raw().nflexbending as usize
    }
    pub fn nefmCvert(&self) -> usize {
        self.raw().nefmCvert as usize
    }
    pub fn nflexelemedge(&self) -> usize {
        self.raw().nflexelemedge as usize
    }
    pub fn nflexshelldata(&self) -> usize {
        self.raw().nflexshelldata as usize
    }
    pub fn nflexcell(&self) -> usize {
        self.raw().nflexcell as usize
    }
    pub fn nflexcagevert(&self) -> usize {
        self.raw().nflexcagevert as usize
    }
    pub fn nflextexcoord(&self) -> usize {
        self.raw().nflextexcoord as usize
    }
    pub fn nJfe(&self) -> usize {
        self.raw().nJfe as usize
    }
    pub fn nmesh(&self) -> usize {
        self.raw().nmesh as usize
    }
    pub fn nmeshvert(&self) -> usize {
        self.raw().nmeshvert as usize
    }
    pub fn nmeshnormal(&self) -> usize {
        self.raw().nmeshnormal as usize
    }
    pub fn nmeshtexcoord(&self) -> usize {
        self.raw().nmeshtexcoord as usize
    }
    pub fn nmeshface(&self) -> usize {
        self.raw().nmeshface as usize
    }
    pub fn nmeshgraph(&self) -> usize {
        self.raw().nmeshgraph as usize
    }
    pub fn nmeshhullvert(&self) -> usize {
        self.raw().nmeshhullvert as usize
    }
    pub fn nmeshhullblk(&self) -> usize {
        self.raw().nmeshhullblk as usize
    }
    pub fn nmeshpoly(&self) -> usize {
        self.raw().nmeshpoly as usize
    }
    pub fn nmeshpolyvert(&self) -> usize {
        self.raw().nmeshpolyvert as usize
    }
    pub fn nmeshpolymap(&self) -> usize {
        self.raw().nmeshpolymap as usize
    }
    pub fn nskin(&self) -> usize {
        self.raw().nskin as usize
    }
    pub fn nskinvert(&self) -> usize {
        self.raw().nskinvert as usize
    }
    pub fn nskintexvert(&self) -> usize {
        self.raw().nskintexvert as usize
    }
    pub fn nskinface(&self) -> usize {
        self.raw().nskinface as usize
    }
    pub fn nskinbone(&self) -> usize {
        self.raw().nskinbone as usize
    }
    pub fn nskinbonevert(&self) -> usize {
        self.raw().nskinbonevert as usize
    }
    pub fn nhfield(&self) -> usize {
        self.raw().nhfield as usize
    }
    pub fn nhfielddata(&self) -> usize {
        self.raw().nhfielddata as usize
    }
    pub fn ntex(&self) -> usize {
        self.raw().ntex as usize
    }
    pub fn ntexdata(&self) -> usize {
        self.raw().ntexdata as usize
    }
    pub fn nmat(&self) -> usize {
        self.raw().nmat as usize
    }
    pub fn npair(&self) -> usize {
        self.raw().npair as usize
    }
    pub fn nexclude(&self) -> usize {
        self.raw().nexclude as usize
    }
    pub fn neq(&self) -> usize {
        self.raw().neq as usize
    }
    pub fn ntendon(&self) -> usize {
        self.raw().ntendon as usize
    }
    pub fn nJten(&self) -> usize {
        self.raw().nJten as usize
    }
    pub fn nwrap(&self) -> usize {
        self.raw().nwrap as usize
    }
    pub fn ncap(&self) -> usize {
        self.raw().ncap as usize
    }
    pub fn nJtenslip(&self) -> usize {
        self.raw().nJtenslip as usize
    }
    pub fn nsensor(&self) -> usize {
        self.raw().nsensor as usize
    }
    pub fn nnumeric(&self) -> usize {
        self.raw().nnumeric as usize
    }
    pub fn nnumericdata(&self) -> usize {
        self.raw().nnumericdata as usize
    }
    pub fn ntext(&self) -> usize {
        self.raw().ntext as usize
    }
    pub fn ntextdata(&self) -> usize {
        self.raw().ntextdata as usize
    }
    pub fn ntuple(&self) -> usize {
        self.raw().ntuple as usize
    }
    pub fn ntupledata(&self) -> usize {
        self.raw().ntupledata as usize
    }
    pub fn nkey(&self) -> usize {
        self.raw().nkey as usize
    }
    pub fn nmocap(&self) -> usize {
        self.raw().nmocap as usize
    }
    pub fn nplugin(&self) -> usize {
        self.raw().nplugin as usize
    }
    pub fn npluginattr(&self) -> usize {
        self.raw().npluginattr as usize
    }
    pub fn nuser_body(&self) -> usize {
        self.raw().nuser_body as usize
    }
    pub fn nuser_jnt(&self) -> usize {
        self.raw().nuser_jnt as usize
    }
    pub fn nuser_geom(&self) -> usize {
        self.raw().nuser_geom as usize
    }
    pub fn nuser_site(&self) -> usize {
        self.raw().nuser_site as usize
    }
    pub fn nuser_cam(&self) -> usize {
        self.raw().nuser_cam as usize
    }
    pub fn nuser_tendon(&self) -> usize {
        self.raw().nuser_tendon as usize
    }
    pub fn nuser_actuator(&self) -> usize {
        self.raw().nuser_actuator as usize
    }
    pub fn nuser_sensor(&self) -> usize {
        self.raw().nuser_sensor as usize
    }
    pub fn nnames(&self) -> usize {
        self.raw().nnames as usize
    }
    pub fn npaths(&self) -> usize {
        self.raw().npaths as usize
    }
    pub fn nplastic(&self) -> usize {
        self.raw().nplastic as usize
    }
    pub fn nnames_map(&self) -> usize {
        self.raw().nnames_map as usize
    }
    pub fn nJmom(&self) -> usize {
        self.raw().nJmom as usize
    }
    pub fn ngravcomp(&self) -> usize {
        self.raw().ngravcomp as usize
    }
    pub fn nemax(&self) -> usize {
        self.raw().nemax as usize
    }
    pub fn njmax(&self) -> usize {
        self.raw().njmax as usize
    }
    pub fn nconmax(&self) -> usize {
        self.raw().nconmax as usize
    }
    pub fn npolygonmax(&self) -> usize {
        self.raw().npolygonmax as usize
    }
    pub fn nmeshdegmax(&self) -> usize {
        self.raw().nmeshdegmax as usize
    }
    pub fn nuserdata(&self) -> usize {
        self.raw().nuserdata as usize
    }
    pub fn nsensordata(&self) -> usize {
        self.raw().nsensordata as usize
    }
    pub fn npluginstate(&self) -> usize {
        self.raw().npluginstate as usize
    }
    pub fn nhistory(&self) -> usize {
        self.raw().nhistory as usize
    }
    pub fn narena(&self) -> usize {
        self.raw().narena as usize
    }
    pub fn nbuffer(&self) -> usize {
        self.raw().nbuffer as usize
    }
    pub fn qpos0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().qpos0.cast(), model.nq as usize) }
    }
    pub fn qpos0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nq as usize;
        unsafe { slice_mut(self.raw_mut().qpos0.cast(), n) }
    }
    pub fn qpos_spring(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().qpos_spring.cast(), model.nq as usize) }
    }
    pub fn qpos_spring_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nq as usize;
        unsafe { slice_mut(self.raw_mut().qpos_spring.cast(), n) }
    }
    pub fn body_parentid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_parentid.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_parentid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_parentid.cast(), n) }
    }
    pub fn body_rootid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_rootid.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_rootid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_rootid.cast(), n) }
    }
    pub fn body_weldid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_weldid.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_weldid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_weldid.cast(), n) }
    }
    pub fn body_mocapid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_mocapid.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_mocapid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_mocapid.cast(), n) }
    }
    pub fn body_jntnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_jntnum.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_jntnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_jntnum.cast(), n) }
    }
    pub fn body_jntadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_jntadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_jntadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_jntadr.cast(), n) }
    }
    pub fn body_dofnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_dofnum.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_dofnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_dofnum.cast(), n) }
    }
    pub fn body_dofadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_dofadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_dofadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_dofadr.cast(), n) }
    }
    pub fn body_treeid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_treeid.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_treeid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_treeid.cast(), n) }
    }
    pub fn body_geomnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_geomnum.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_geomnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_geomnum.cast(), n) }
    }
    pub fn body_geomadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_geomadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_geomadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_geomadr.cast(), n) }
    }
    pub fn body_simple(&self) -> &[u8] {
        let model = self.raw();
        unsafe { slice(self.raw().body_simple.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_simple_mut(&mut self) -> &mut [u8] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_simple.cast(), n) }
    }
    pub fn body_sameframe(&self) -> &[u8] {
        let model = self.raw();
        unsafe { slice(self.raw().body_sameframe.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_sameframe_mut(&mut self) -> &mut [u8] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_sameframe.cast(), n) }
    }
    pub fn body_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_pos.cast(), model.nbody as usize) }
    }
    pub fn body_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_pos.cast(), n) }
    }
    pub fn body_quat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_quat.cast(), model.nbody as usize) }
    }
    pub fn body_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_quat.cast(), n) }
    }
    pub fn body_ipos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_ipos.cast(), model.nbody as usize) }
    }
    pub fn body_ipos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_ipos.cast(), n) }
    }
    pub fn body_iquat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_iquat.cast(), model.nbody as usize) }
    }
    pub fn body_iquat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_iquat.cast(), n) }
    }
    pub fn body_mass(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().body_mass.cast(), model.nbody as usize) }
    }
    pub fn body_mass_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_mass.cast(), n) }
    }
    pub fn body_subtreemass(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().body_subtreemass.cast(), model.nbody as usize) }
    }
    pub fn body_subtreemass_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_subtreemass.cast(), n) }
    }
    pub fn body_inertia(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_inertia.cast(), model.nbody as usize) }
    }
    pub fn body_inertia_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_inertia.cast(), n) }
    }
    pub fn body_invweight0(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().body_invweight0.cast(), model.nbody as usize) }
    }
    pub fn body_invweight0_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_invweight0.cast(), n) }
    }
    pub fn body_gravcomp(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().body_gravcomp.cast(), model.nbody as usize) }
    }
    pub fn body_gravcomp_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_gravcomp.cast(), n) }
    }
    pub fn body_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().body_margin.cast(), model.nbody as usize) }
    }
    pub fn body_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_margin.cast(), n) }
    }
    pub fn body_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().body_user.cast(),
                model.nbody as usize * model.nuser_body as usize,
            )
        }
    }
    pub fn body_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nbody as usize * model.nuser_body as usize;
        unsafe { slice_mut(self.raw_mut().body_user.cast(), n) }
    }
    pub fn body_plugin(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_plugin.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_plugin_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_plugin.cast(), n) }
    }
    pub fn body_contype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_contype.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_contype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_contype.cast(), n) }
    }
    pub fn body_conaffinity(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_conaffinity.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_conaffinity_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_conaffinity.cast(), n) }
    }
    pub fn body_bvhadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_bvhadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_bvhadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_bvhadr.cast(), n) }
    }
    pub fn body_bvhnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().body_bvhnum.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_bvhnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_bvhnum.cast(), n) }
    }
    pub fn bvh_depth(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().bvh_depth.cast(), model.nbvh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn bvh_depth_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbvh as usize;
        unsafe { slice_mut(self.raw_mut().bvh_depth.cast(), n) }
    }
    pub fn bvh_child(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().bvh_child.cast(), model.nbvh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn bvh_child_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nbvh as usize;
        unsafe { slice_mut(self.raw_mut().bvh_child.cast(), n) }
    }
    pub fn bvh_nodeid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().bvh_nodeid.cast(), model.nbvh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn bvh_nodeid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbvh as usize;
        unsafe { slice_mut(self.raw_mut().bvh_nodeid.cast(), n) }
    }
    pub fn bvh_aabb(&self) -> &[[f64; 6]] {
        let model = self.raw();
        unsafe { slice(self.raw().bvh_aabb.cast(), model.nbvhstatic as usize) }
    }
    pub fn bvh_aabb_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.raw();
        let n = model.nbvhstatic as usize;
        unsafe { slice_mut(self.raw_mut().bvh_aabb.cast(), n) }
    }
    pub fn oct_depth(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().oct_depth.cast(), model.noct as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn oct_depth_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.noct as usize;
        unsafe { slice_mut(self.raw_mut().oct_depth.cast(), n) }
    }
    pub fn oct_child(&self) -> &[[i32; 8]] {
        let model = self.raw();
        unsafe { slice(self.raw().oct_child.cast(), model.noct as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn oct_child_mut(&mut self) -> &mut [[i32; 8]] {
        let model = self.raw();
        let n = model.noct as usize;
        unsafe { slice_mut(self.raw_mut().oct_child.cast(), n) }
    }
    pub fn oct_aabb(&self) -> &[[f64; 6]] {
        let model = self.raw();
        unsafe { slice(self.raw().oct_aabb.cast(), model.noct as usize) }
    }
    pub fn oct_aabb_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.raw();
        let n = model.noct as usize;
        unsafe { slice_mut(self.raw_mut().oct_aabb.cast(), n) }
    }
    pub fn oct_coeff(&self) -> &[[f64; 8]] {
        let model = self.raw();
        unsafe { slice(self.raw().oct_coeff.cast(), model.noct as usize) }
    }
    pub fn oct_coeff_mut(&mut self) -> &mut [[f64; 8]] {
        let model = self.raw();
        let n = model.noct as usize;
        unsafe { slice_mut(self.raw_mut().oct_coeff.cast(), n) }
    }
    pub fn jnt_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_type.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_type.cast(), n) }
    }
    pub fn jnt_qposadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_qposadr.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_qposadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_qposadr.cast(), n) }
    }
    pub fn jnt_dofadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_dofadr.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_dofadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_dofadr.cast(), n) }
    }
    pub fn jnt_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_bodyid.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_bodyid.cast(), n) }
    }
    pub fn jnt_actuatorid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_actuatorid.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_actuatorid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_actuatorid.cast(), n) }
    }
    pub fn jnt_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_group.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_group.cast(), n) }
    }
    pub fn jnt_plasticadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_plasticadr.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_plasticadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_plasticadr.cast(), n) }
    }
    pub fn jnt_limited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_limited.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_limited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_limited.cast(), n) }
    }
    pub fn jnt_actfrclimited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_actfrclimited.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_actfrclimited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_actfrclimited.cast(), n) }
    }
    pub fn jnt_actgravcomp(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_actgravcomp.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn jnt_actgravcomp_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_actgravcomp.cast(), n) }
    }
    pub fn jnt_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_solref.cast(), model.njnt as usize) }
    }
    pub fn jnt_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_solref.cast(), n) }
    }
    pub fn jnt_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_solimp.cast(), model.njnt as usize) }
    }
    pub fn jnt_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_solimp.cast(), n) }
    }
    pub fn jnt_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_pos.cast(), model.njnt as usize) }
    }
    pub fn jnt_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_pos.cast(), n) }
    }
    pub fn jnt_axis(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_axis.cast(), model.njnt as usize) }
    }
    pub fn jnt_axis_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_axis.cast(), n) }
    }
    pub fn jnt_stiffness(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_stiffness.cast(), model.njnt as usize) }
    }
    pub fn jnt_stiffness_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_stiffness.cast(), n) }
    }
    pub fn jnt_stiffnesspoly(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_stiffnesspoly.cast(), model.njnt as usize) }
    }
    pub fn jnt_stiffnesspoly_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_stiffnesspoly.cast(), n) }
    }
    pub fn jnt_springyield(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_springyield.cast(), model.njnt as usize) }
    }
    pub fn jnt_springyield_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_springyield.cast(), n) }
    }
    pub fn jnt_range(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_range.cast(), model.njnt as usize) }
    }
    pub fn jnt_range_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_range.cast(), n) }
    }
    pub fn jnt_actfrcrange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_actfrcrange.cast(), model.njnt as usize) }
    }
    pub fn jnt_actfrcrange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_actfrcrange.cast(), n) }
    }
    pub fn jnt_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().jnt_margin.cast(), model.njnt as usize) }
    }
    pub fn jnt_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_margin.cast(), n) }
    }
    pub fn jnt_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().jnt_user.cast(),
                model.njnt as usize * model.nuser_jnt as usize,
            )
        }
    }
    pub fn jnt_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.njnt as usize * model.nuser_jnt as usize;
        unsafe { slice_mut(self.raw_mut().jnt_user.cast(), n) }
    }
    pub fn dof_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_bodyid.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_bodyid.cast(), n) }
    }
    pub fn dof_jntid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_jntid.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_jntid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_jntid.cast(), n) }
    }
    pub fn dof_parentid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_parentid.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_parentid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_parentid.cast(), n) }
    }
    pub fn dof_treeid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_treeid.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_treeid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_treeid.cast(), n) }
    }
    pub fn dof_Madr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_Madr.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_Madr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_Madr.cast(), n) }
    }
    pub fn dof_simplenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_simplenum.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_simplenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_simplenum.cast(), n) }
    }
    pub fn dof_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_solref.cast(), model.nv as usize) }
    }
    pub fn dof_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_solref.cast(), n) }
    }
    pub fn dof_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_solimp.cast(), model.nv as usize) }
    }
    pub fn dof_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_solimp.cast(), n) }
    }
    pub fn dof_frictionloss(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_frictionloss.cast(), model.nv as usize) }
    }
    pub fn dof_frictionloss_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_frictionloss.cast(), n) }
    }
    pub fn dof_armature(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_armature.cast(), model.nv as usize) }
    }
    pub fn dof_armature_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_armature.cast(), n) }
    }
    pub fn dof_damping(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_damping.cast(), model.nv as usize) }
    }
    pub fn dof_damping_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_damping.cast(), n) }
    }
    pub fn dof_dampingpoly(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_dampingpoly.cast(), model.nv as usize) }
    }
    pub fn dof_dampingpoly_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_dampingpoly.cast(), n) }
    }
    pub fn dof_invweight0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_invweight0.cast(), model.nv as usize) }
    }
    pub fn dof_invweight0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_invweight0.cast(), n) }
    }
    pub fn dof_M0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_M0.cast(), model.nv as usize) }
    }
    pub fn dof_M0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_M0.cast(), n) }
    }
    pub fn dof_length(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().dof_length.cast(), model.nv as usize) }
    }
    pub fn dof_length_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_length.cast(), n) }
    }
    pub fn tree_bodyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tree_bodyadr.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_bodyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_bodyadr.cast(), n) }
    }
    pub fn tree_bodynum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tree_bodynum.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_bodynum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_bodynum.cast(), n) }
    }
    pub fn tree_dofadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tree_dofadr.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_dofadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_dofadr.cast(), n) }
    }
    pub fn tree_dofnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tree_dofnum.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_dofnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_dofnum.cast(), n) }
    }
    pub fn tree_sleep_policy(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tree_sleep_policy.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_sleep_policy_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_sleep_policy.cast(), n) }
    }
    pub fn geom_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_type.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_type.cast(), n) }
    }
    pub fn geom_contype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_contype.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_contype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_contype.cast(), n) }
    }
    pub fn geom_conaffinity(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_conaffinity.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_conaffinity_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_conaffinity.cast(), n) }
    }
    pub fn geom_condim(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_condim.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_condim_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_condim.cast(), n) }
    }
    pub fn geom_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_bodyid.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_bodyid.cast(), n) }
    }
    pub fn geom_dataid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_dataid.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_dataid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_dataid.cast(), n) }
    }
    pub fn geom_matid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_matid.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_matid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_matid.cast(), n) }
    }
    pub fn geom_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_group.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_group.cast(), n) }
    }
    pub fn geom_priority(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_priority.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_priority_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_priority.cast(), n) }
    }
    pub fn geom_plugin(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_plugin.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_plugin_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_plugin.cast(), n) }
    }
    pub fn geom_sameframe(&self) -> &[u8] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_sameframe.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_sameframe_mut(&mut self) -> &mut [u8] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_sameframe.cast(), n) }
    }
    pub fn geom_castshadow(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_castshadow.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn geom_castshadow_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_castshadow.cast(), n) }
    }
    pub fn geom_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_solref.cast(), model.ngeom as usize) }
    }
    pub fn geom_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_solref.cast(), n) }
    }
    pub fn geom_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_solimp.cast(), model.ngeom as usize) }
    }
    pub fn geom_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_solimp.cast(), n) }
    }
    pub fn geom_size(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_size.cast(), model.ngeom as usize) }
    }
    pub fn geom_size_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_size.cast(), n) }
    }
    pub fn geom_aabb(&self) -> &[[f64; 6]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_aabb.cast(), model.ngeom as usize) }
    }
    pub fn geom_aabb_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_aabb.cast(), n) }
    }
    pub fn geom_rbound(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_rbound.cast(), model.ngeom as usize) }
    }
    pub fn geom_rbound_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_rbound.cast(), n) }
    }
    pub fn geom_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_pos.cast(), model.ngeom as usize) }
    }
    pub fn geom_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_pos.cast(), n) }
    }
    pub fn geom_quat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_quat.cast(), model.ngeom as usize) }
    }
    pub fn geom_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_quat.cast(), n) }
    }
    pub fn geom_friction(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_friction.cast(), model.ngeom as usize) }
    }
    pub fn geom_friction_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_friction.cast(), n) }
    }
    pub fn geom_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_margin.cast(), model.ngeom as usize) }
    }
    pub fn geom_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_margin.cast(), n) }
    }
    pub fn geom_gap(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_gap.cast(), model.ngeom as usize) }
    }
    pub fn geom_gap_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_gap.cast(), n) }
    }
    pub fn geom_surfacevel(&self) -> &[[f64; 6]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_surfacevel.cast(), model.ngeom as usize) }
    }
    pub fn geom_surfacevel_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_surfacevel.cast(), n) }
    }
    pub fn geom_adhesion(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_adhesion.cast(), model.ngeom as usize) }
    }
    pub fn geom_adhesion_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_adhesion.cast(), n) }
    }
    pub fn geom_fluid(&self) -> &[[f64; 12]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_fluid.cast(), model.ngeom as usize) }
    }
    pub fn geom_fluid_mut(&mut self) -> &mut [[f64; 12]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_fluid.cast(), n) }
    }
    pub fn geom_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().geom_user.cast(),
                model.ngeom as usize * model.nuser_geom as usize,
            )
        }
    }
    pub fn geom_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ngeom as usize * model.nuser_geom as usize;
        unsafe { slice_mut(self.raw_mut().geom_user.cast(), n) }
    }
    pub fn geom_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().geom_rgba.cast(), model.ngeom as usize) }
    }
    pub fn geom_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_rgba.cast(), n) }
    }
    pub fn site_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().site_type.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_type.cast(), n) }
    }
    pub fn site_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().site_bodyid.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_bodyid.cast(), n) }
    }
    pub fn site_dataid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().site_dataid.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_dataid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_dataid.cast(), n) }
    }
    pub fn site_matid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().site_matid.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_matid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_matid.cast(), n) }
    }
    pub fn site_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().site_group.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_group.cast(), n) }
    }
    pub fn site_sameframe(&self) -> &[u8] {
        let model = self.raw();
        unsafe { slice(self.raw().site_sameframe.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn site_sameframe_mut(&mut self) -> &mut [u8] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_sameframe.cast(), n) }
    }
    pub fn site_size(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().site_size.cast(), model.nsite as usize) }
    }
    pub fn site_size_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_size.cast(), n) }
    }
    pub fn site_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().site_pos.cast(), model.nsite as usize) }
    }
    pub fn site_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_pos.cast(), n) }
    }
    pub fn site_quat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().site_quat.cast(), model.nsite as usize) }
    }
    pub fn site_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_quat.cast(), n) }
    }
    pub fn site_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().site_user.cast(),
                model.nsite as usize * model.nuser_site as usize,
            )
        }
    }
    pub fn site_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nsite as usize * model.nuser_site as usize;
        unsafe { slice_mut(self.raw_mut().site_user.cast(), n) }
    }
    pub fn site_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().site_rgba.cast(), model.nsite as usize) }
    }
    pub fn site_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_rgba.cast(), n) }
    }
    pub fn cam_mode(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_mode.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_mode_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_mode.cast(), n) }
    }
    pub fn cam_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_bodyid.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_bodyid.cast(), n) }
    }
    pub fn cam_targetbodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_targetbodyid.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_targetbodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_targetbodyid.cast(), n) }
    }
    pub fn cam_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_pos.cast(), model.ncam as usize) }
    }
    pub fn cam_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_pos.cast(), n) }
    }
    pub fn cam_quat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_quat.cast(), model.ncam as usize) }
    }
    pub fn cam_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_quat.cast(), n) }
    }
    pub fn cam_poscom0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_poscom0.cast(), model.ncam as usize) }
    }
    pub fn cam_poscom0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_poscom0.cast(), n) }
    }
    pub fn cam_pos0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_pos0.cast(), model.ncam as usize) }
    }
    pub fn cam_pos0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_pos0.cast(), n) }
    }
    pub fn cam_mat0(&self) -> &[[f64; 9]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_mat0.cast(), model.ncam as usize) }
    }
    pub fn cam_mat0_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_mat0.cast(), n) }
    }
    pub fn cam_projection(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_projection.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_projection_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_projection.cast(), n) }
    }
    pub fn cam_fovy(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_fovy.cast(), model.ncam as usize) }
    }
    pub fn cam_fovy_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_fovy.cast(), n) }
    }
    pub fn cam_ipd(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_ipd.cast(), model.ncam as usize) }
    }
    pub fn cam_ipd_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_ipd.cast(), n) }
    }
    pub fn cam_resolution(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_resolution.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_resolution_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_resolution.cast(), n) }
    }
    pub fn cam_output(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_output.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cam_output_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_output.cast(), n) }
    }
    pub fn cam_sensorsize(&self) -> &[[f32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_sensorsize.cast(), model.ncam as usize) }
    }
    pub fn cam_sensorsize_mut(&mut self) -> &mut [[f32; 2]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_sensorsize.cast(), n) }
    }
    pub fn cam_intrinsic(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_intrinsic.cast(), model.ncam as usize) }
    }
    pub fn cam_intrinsic_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_intrinsic.cast(), n) }
    }
    pub fn cam_distortion(&self) -> &[[f32; 8]] {
        let model = self.raw();
        unsafe { slice(self.raw().cam_distortion.cast(), model.ncam as usize) }
    }
    pub fn cam_distortion_mut(&mut self) -> &mut [[f32; 8]] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_distortion.cast(), n) }
    }
    pub fn cam_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().cam_user.cast(),
                model.ncam as usize * model.nuser_cam as usize,
            )
        }
    }
    pub fn cam_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ncam as usize * model.nuser_cam as usize;
        unsafe { slice_mut(self.raw_mut().cam_user.cast(), n) }
    }
    pub fn light_mode(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_mode.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_mode_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_mode.cast(), n) }
    }
    pub fn light_bodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_bodyid.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_bodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_bodyid.cast(), n) }
    }
    pub fn light_targetbodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_targetbodyid.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_targetbodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_targetbodyid.cast(), n) }
    }
    pub fn light_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_type.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_type.cast(), n) }
    }
    pub fn light_texid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_texid.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_texid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_texid.cast(), n) }
    }
    pub fn light_castshadow(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().light_castshadow.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_castshadow_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_castshadow.cast(), n) }
    }
    pub fn light_bulbradius(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_bulbradius.cast(), model.nlight as usize) }
    }
    pub fn light_bulbradius_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_bulbradius.cast(), n) }
    }
    pub fn light_intensity(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_intensity.cast(), model.nlight as usize) }
    }
    pub fn light_intensity_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_intensity.cast(), n) }
    }
    pub fn light_range(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_range.cast(), model.nlight as usize) }
    }
    pub fn light_range_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_range.cast(), n) }
    }
    pub fn light_active(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().light_active.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn light_active_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_active.cast(), n) }
    }
    pub fn light_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_pos.cast(), model.nlight as usize) }
    }
    pub fn light_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_pos.cast(), n) }
    }
    pub fn light_dir(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_dir.cast(), model.nlight as usize) }
    }
    pub fn light_dir_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_dir.cast(), n) }
    }
    pub fn light_poscom0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_poscom0.cast(), model.nlight as usize) }
    }
    pub fn light_poscom0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_poscom0.cast(), n) }
    }
    pub fn light_pos0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_pos0.cast(), model.nlight as usize) }
    }
    pub fn light_pos0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_pos0.cast(), n) }
    }
    pub fn light_dir0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_dir0.cast(), model.nlight as usize) }
    }
    pub fn light_dir0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_dir0.cast(), n) }
    }
    pub fn light_attenuation(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_attenuation.cast(), model.nlight as usize) }
    }
    pub fn light_attenuation_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_attenuation.cast(), n) }
    }
    pub fn light_cutoff(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_cutoff.cast(), model.nlight as usize) }
    }
    pub fn light_cutoff_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_cutoff.cast(), n) }
    }
    pub fn light_softness(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_softness.cast(), model.nlight as usize) }
    }
    pub fn light_softness_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_softness.cast(), n) }
    }
    pub fn light_exponent(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().light_exponent.cast(), model.nlight as usize) }
    }
    pub fn light_exponent_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_exponent.cast(), n) }
    }
    pub fn light_ambient(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_ambient.cast(), model.nlight as usize) }
    }
    pub fn light_ambient_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_ambient.cast(), n) }
    }
    pub fn light_diffuse(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_diffuse.cast(), model.nlight as usize) }
    }
    pub fn light_diffuse_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_diffuse.cast(), n) }
    }
    pub fn light_specular(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().light_specular.cast(), model.nlight as usize) }
    }
    pub fn light_specular_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_specular.cast(), n) }
    }
    pub fn flex_contype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_contype.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_contype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_contype.cast(), n) }
    }
    pub fn flex_conaffinity(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_conaffinity.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_conaffinity_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_conaffinity.cast(), n) }
    }
    pub fn flex_condim(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_condim.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_condim_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_condim.cast(), n) }
    }
    pub fn flex_priority(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_priority.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_priority_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_priority.cast(), n) }
    }
    pub fn flex_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_solref.cast(), model.nflex as usize) }
    }
    pub fn flex_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_solref.cast(), n) }
    }
    pub fn flex_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_solimp.cast(), model.nflex as usize) }
    }
    pub fn flex_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_solimp.cast(), n) }
    }
    pub fn flex_friction(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_friction.cast(), model.nflex as usize) }
    }
    pub fn flex_friction_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_friction.cast(), n) }
    }
    pub fn flex_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_margin.cast(), model.nflex as usize) }
    }
    pub fn flex_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_margin.cast(), n) }
    }
    pub fn flex_gap(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_gap.cast(), model.nflex as usize) }
    }
    pub fn flex_gap_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_gap.cast(), n) }
    }
    pub fn flex_selfcollide(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_selfcollide.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_selfcollide_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_selfcollide.cast(), n) }
    }
    pub fn flex_activelayers(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_activelayers.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_activelayers_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_activelayers.cast(), n) }
    }
    pub fn flex_adhesion(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_adhesion.cast(), model.nflex as usize) }
    }
    pub fn flex_adhesion_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_adhesion.cast(), n) }
    }
    pub fn flex_adhesionside(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_adhesionside.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_adhesionside_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_adhesionside.cast(), n) }
    }
    pub fn flex_ipc(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_ipc.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_ipc_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_ipc.cast(), n) }
    }
    pub fn flex_dim(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_dim.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_dim_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_dim.cast(), n) }
    }
    pub fn flex_matid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_matid.cast(), model.nflexelem as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_matid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexelem as usize;
        unsafe { slice_mut(self.raw_mut().flex_matid.cast(), n) }
    }
    pub fn flex_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_group.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_group.cast(), n) }
    }
    pub fn flex_interp(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_interp.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_interp_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_interp.cast(), n) }
    }
    pub fn flex_cellnum(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_cellnum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_cellnum_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_cellnum.cast(), n) }
    }
    pub fn flex_celladr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_celladr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_celladr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_celladr.cast(), n) }
    }
    pub fn flex_cagevertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_cagevertadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_cagevertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_cagevertadr.cast(), n) }
    }
    pub fn flex_nodeadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_nodeadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_nodeadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_nodeadr.cast(), n) }
    }
    pub fn flex_nodenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_nodenum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_nodenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_nodenum.cast(), n) }
    }
    pub fn flex_vertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vertadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_vertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertadr.cast(), n) }
    }
    pub fn flex_vertnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vertnum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_vertnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertnum.cast(), n) }
    }
    pub fn flex_edgeadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgeadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_edgeadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgeadr.cast(), n) }
    }
    pub fn flex_edgenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgenum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_edgenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgenum.cast(), n) }
    }
    pub fn flex_elemadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elemadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemadr.cast(), n) }
    }
    pub fn flex_elemnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elemnum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemnum.cast(), n) }
    }
    pub fn flex_elemdataadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elemdataadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemdataadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemdataadr.cast(), n) }
    }
    pub fn flex_stiffnessadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_stiffnessadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_stiffnessadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_stiffnessadr.cast(), n) }
    }
    pub fn flex_elemedgeadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elemedgeadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemedgeadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemedgeadr.cast(), n) }
    }
    pub fn flex_bendingadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_bendingadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_bendingadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_bendingadr.cast(), n) }
    }
    pub fn flex_plasticadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_plasticadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_plasticadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_plasticadr.cast(), n) }
    }
    pub fn flex_plasticmode(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_plasticmode.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_plasticmode_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_plasticmode.cast(), n) }
    }
    pub fn flex_shellnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_shellnum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_shellnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_shellnum.cast(), n) }
    }
    pub fn flex_shelldataadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_shelldataadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_shelldataadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_shelldataadr.cast(), n) }
    }
    pub fn flex_texcoordadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_texcoordadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_texcoordadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_texcoordadr.cast(), n) }
    }
    pub fn flex_nodebodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_nodebodyid.cast(), model.nflexnode as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_nodebodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexnode as usize;
        unsafe { slice_mut(self.raw_mut().flex_nodebodyid.cast(), n) }
    }
    pub fn flex_vertbodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vertbodyid.cast(), model.nflexvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_vertbodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertbodyid.cast(), n) }
    }
    pub fn flex_vertcell(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vertcell.cast(), model.nflexvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_vertcell_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertcell.cast(), n) }
    }
    pub fn flex_cellempty(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_cellempty.cast(), model.nflexcell as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_cellempty_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflexcell as usize;
        unsafe { slice_mut(self.raw_mut().flex_cellempty.cast(), n) }
    }
    pub fn flex_cagediag(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_cagediag.cast(), model.nflexcell as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_cagediag_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflexcell as usize;
        unsafe { slice_mut(self.raw_mut().flex_cagediag.cast(), n) }
    }
    pub fn flex_vertnode(&self) -> &[[i32; 4]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_vertnode.cast(),
                model.nflexcagevert as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_vertnode_mut(&mut self) -> &mut [[i32; 4]] {
        let model = self.raw();
        let n = model.nflexcagevert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertnode.cast(), n) }
    }
    pub fn flex_vertweight(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_vertweight.cast(),
                model.nflexcagevert as usize,
            )
        }
    }
    pub fn flex_vertweight_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nflexcagevert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vertweight.cast(), n) }
    }
    pub fn flex_edge(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edge.cast(), model.nflexedge as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_edge_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flex_edge.cast(), n) }
    }
    pub fn flex_edgeflap(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgeflap.cast(), model.nflexedge as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_edgeflap_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgeflap.cast(), n) }
    }
    pub fn flex_elem(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elem.cast(), model.nflexelemdata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elem_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexelemdata as usize;
        unsafe { slice_mut(self.raw_mut().flex_elem.cast(), n) }
    }
    pub fn flex_elemtexcoord(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_elemtexcoord.cast(),
                model.nflexelemdata as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemtexcoord_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexelemdata as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemtexcoord.cast(), n) }
    }
    pub fn flex_elemedge(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_elemedge.cast(),
                model.nflexelemedge as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemedge_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexelemedge as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemedge.cast(), n) }
    }
    pub fn flex_elemlayer(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_elemlayer.cast(), model.nflexelem as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_elemlayer_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexelem as usize;
        unsafe { slice_mut(self.raw_mut().flex_elemlayer.cast(), n) }
    }
    pub fn flex_shell(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_shell.cast(), model.nflexshelldata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_shell_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexshelldata as usize;
        unsafe { slice_mut(self.raw_mut().flex_shell.cast(), n) }
    }
    pub fn flex_vert(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vert.cast(), model.nflexvert as usize) }
    }
    pub fn flex_vert_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vert.cast(), n) }
    }
    pub fn flex_vert0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_vert0.cast(), model.nflexvert as usize) }
    }
    pub fn flex_vert0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flex_vert0.cast(), n) }
    }
    pub fn flex_node(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_node.cast(), model.nflexnode as usize) }
    }
    pub fn flex_node_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflexnode as usize;
        unsafe { slice_mut(self.raw_mut().flex_node.cast(), n) }
    }
    pub fn flex_node0(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_node0.cast(), model.nflexnode as usize) }
    }
    pub fn flex_node0_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflexnode as usize;
        unsafe { slice_mut(self.raw_mut().flex_node0.cast(), n) }
    }
    pub fn flexedge_length0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flexedge_length0.cast(), model.nflexedge as usize) }
    }
    pub fn flexedge_length0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_length0.cast(), n) }
    }
    pub fn flexedge_invweight0(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flexedge_invweight0.cast(),
                model.nflexedge as usize,
            )
        }
    }
    pub fn flexedge_invweight0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_invweight0.cast(), n) }
    }
    pub fn flexvert_weight0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flexvert_weight0.cast(), model.nflexvert as usize) }
    }
    pub fn flexvert_weight0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flexvert_weight0.cast(), n) }
    }
    pub fn flexelem_weight0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flexelem_weight0.cast(), model.nflexelem as usize) }
    }
    pub fn flexelem_weight0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexelem as usize;
        unsafe { slice_mut(self.raw_mut().flexelem_weight0.cast(), n) }
    }
    pub fn flex_radius(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_radius.cast(), model.nflex as usize) }
    }
    pub fn flex_radius_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_radius.cast(), n) }
    }
    pub fn flex_size(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_size.cast(), model.nflex as usize) }
    }
    pub fn flex_size_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_size.cast(), n) }
    }
    pub fn flex_stiffness(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_stiffness.cast(),
                model.nflexstiffness as usize,
            )
        }
    }
    pub fn flex_stiffness_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexstiffness as usize;
        unsafe { slice_mut(self.raw_mut().flex_stiffness.cast(), n) }
    }
    pub fn flex_bending(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_bending.cast(), model.nflexbending as usize) }
    }
    pub fn flex_bending_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflexbending as usize;
        unsafe { slice_mut(self.raw_mut().flex_bending.cast(), n) }
    }
    pub fn efmC_perm(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().efmC_perm.cast(), model.nefmCvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn efmC_perm_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nefmCvert as usize;
        unsafe { slice_mut(self.raw_mut().efmC_perm.cast(), n) }
    }
    pub fn flex_damping(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_damping.cast(), model.nflex as usize) }
    }
    pub fn flex_damping_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_damping.cast(), n) }
    }
    pub fn flex_yield(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_yield.cast(), model.nflex as usize) }
    }
    pub fn flex_yield_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_yield.cast(), n) }
    }
    pub fn flex_edgestiffness(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgestiffness.cast(), model.nflex as usize) }
    }
    pub fn flex_edgestiffness_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgestiffness.cast(), n) }
    }
    pub fn flex_edgedamping(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgedamping.cast(), model.nflex as usize) }
    }
    pub fn flex_edgedamping_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgedamping.cast(), n) }
    }
    pub fn flex_edgeequality(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_edgeequality.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_edgeequality_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_edgeequality.cast(), n) }
    }
    pub fn flex_rigid(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_rigid.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_rigid_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_rigid.cast(), n) }
    }
    pub fn flexedge_rigid(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flexedge_rigid.cast(), model.nflexedge as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flexedge_rigid_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_rigid.cast(), n) }
    }
    pub fn flex_centered(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_centered.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_centered_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_centered.cast(), n) }
    }
    pub fn flex_flatskin(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_flatskin.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_flatskin_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_flatskin.cast(), n) }
    }
    pub fn flex_bvhadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_bvhadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_bvhadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_bvhadr.cast(), n) }
    }
    pub fn flex_bvhnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_bvhnum.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_bvhnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_bvhnum.cast(), n) }
    }
    pub fn flexedge_J_rownnz(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flexedge_J_rownnz.cast(),
                model.nflexedge as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flexedge_J_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_J_rownnz.cast(), n) }
    }
    pub fn flexedge_J_rowadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flexedge_J_rowadr.cast(),
                model.nflexedge as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flexedge_J_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_J_rowadr.cast(), n) }
    }
    pub fn flexedge_J_colind(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().flexedge_J_colind.cast(), model.nJfe as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flexedge_J_colind_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nJfe as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_J_colind.cast(), n) }
    }
    pub fn flex_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().flex_rgba.cast(), model.nflex as usize) }
    }
    pub fn flex_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_rgba.cast(), n) }
    }
    pub fn flex_texcoord(&self) -> &[[f32; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().flex_texcoord.cast(),
                model.nflextexcoord as usize,
            )
        }
    }
    pub fn flex_texcoord_mut(&mut self) -> &mut [[f32; 2]] {
        let model = self.raw();
        let n = model.nflextexcoord as usize;
        unsafe { slice_mut(self.raw_mut().flex_texcoord.cast(), n) }
    }
    pub fn mesh_vertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_vertadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_vertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_vertadr.cast(), n) }
    }
    pub fn mesh_vertnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_vertnum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_vertnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_vertnum.cast(), n) }
    }
    pub fn mesh_faceadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_faceadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_faceadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_faceadr.cast(), n) }
    }
    pub fn mesh_facenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_facenum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_facenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_facenum.cast(), n) }
    }
    pub fn mesh_bvhadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_bvhadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_bvhadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_bvhadr.cast(), n) }
    }
    pub fn mesh_bvhnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_bvhnum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_bvhnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_bvhnum.cast(), n) }
    }
    pub fn mesh_octadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_octadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_octadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_octadr.cast(), n) }
    }
    pub fn mesh_octnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_octnum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_octnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_octnum.cast(), n) }
    }
    pub fn mesh_normaladr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_normaladr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_normaladr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_normaladr.cast(), n) }
    }
    pub fn mesh_normalnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_normalnum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_normalnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_normalnum.cast(), n) }
    }
    pub fn mesh_texcoordadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_texcoordadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_texcoordadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_texcoordadr.cast(), n) }
    }
    pub fn mesh_texcoordnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_texcoordnum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_texcoordnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_texcoordnum.cast(), n) }
    }
    pub fn mesh_graphadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_graphadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_graphadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_graphadr.cast(), n) }
    }
    pub fn mesh_hullvertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_hullvertadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_hullvertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_hullvertadr.cast(), n) }
    }
    pub fn mesh_extrema(&self) -> &[[i32; 27]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_extrema.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_extrema_mut(&mut self) -> &mut [[i32; 27]] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_extrema.cast(), n) }
    }
    pub fn mesh_vert(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_vert.cast(), model.nmeshvert as usize) }
    }
    pub fn mesh_vert_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nmeshvert as usize;
        unsafe { slice_mut(self.raw_mut().mesh_vert.cast(), n) }
    }
    pub fn mesh_normal(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_normal.cast(), model.nmeshnormal as usize) }
    }
    pub fn mesh_normal_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nmeshnormal as usize;
        unsafe { slice_mut(self.raw_mut().mesh_normal.cast(), n) }
    }
    pub fn mesh_texcoord(&self) -> &[[f32; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().mesh_texcoord.cast(),
                model.nmeshtexcoord as usize,
            )
        }
    }
    pub fn mesh_texcoord_mut(&mut self) -> &mut [[f32; 2]] {
        let model = self.raw();
        let n = model.nmeshtexcoord as usize;
        unsafe { slice_mut(self.raw_mut().mesh_texcoord.cast(), n) }
    }
    pub fn mesh_face(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_face.cast(), model.nmeshface as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_face_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nmeshface as usize;
        unsafe { slice_mut(self.raw_mut().mesh_face.cast(), n) }
    }
    pub fn mesh_facenormal(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_facenormal.cast(), model.nmeshface as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_facenormal_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nmeshface as usize;
        unsafe { slice_mut(self.raw_mut().mesh_facenormal.cast(), n) }
    }
    pub fn mesh_facetexcoord(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().mesh_facetexcoord.cast(),
                model.nmeshface as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_facetexcoord_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nmeshface as usize;
        unsafe { slice_mut(self.raw_mut().mesh_facetexcoord.cast(), n) }
    }
    pub fn mesh_graph(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_graph.cast(), model.nmeshgraph as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_graph_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshgraph as usize;
        unsafe { slice_mut(self.raw_mut().mesh_graph.cast(), n) }
    }
    pub fn mesh_hullblk(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_hullblk.cast(), model.nmeshhullvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_hullblk_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nmeshhullvert as usize;
        unsafe { slice_mut(self.raw_mut().mesh_hullblk.cast(), n) }
    }
    pub fn mesh_hulledge_vert(&self) -> &[[f32; 12]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().mesh_hulledge_vert.cast(),
                model.nmeshhullblk as usize,
            )
        }
    }
    pub fn mesh_hulledge_vert_mut(&mut self) -> &mut [[f32; 12]] {
        let model = self.raw();
        let n = model.nmeshhullblk as usize;
        unsafe { slice_mut(self.raw_mut().mesh_hulledge_vert.cast(), n) }
    }
    pub fn mesh_hulledge_id(&self) -> &[[i32; 4]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().mesh_hulledge_id.cast(),
                model.nmeshhullblk as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_hulledge_id_mut(&mut self) -> &mut [[i32; 4]] {
        let model = self.raw();
        let n = model.nmeshhullblk as usize;
        unsafe { slice_mut(self.raw_mut().mesh_hulledge_id.cast(), n) }
    }
    pub fn mesh_scale(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_scale.cast(), model.nmesh as usize) }
    }
    pub fn mesh_scale_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_scale.cast(), n) }
    }
    pub fn mesh_pos(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_pos.cast(), model.nmesh as usize) }
    }
    pub fn mesh_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_pos.cast(), n) }
    }
    pub fn mesh_quat(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_quat.cast(), model.nmesh as usize) }
    }
    pub fn mesh_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_quat.cast(), n) }
    }
    pub fn mesh_pathadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_pathadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_pathadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_pathadr.cast(), n) }
    }
    pub fn mesh_polynum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polynum.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polynum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polynum.cast(), n) }
    }
    pub fn mesh_polyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polyadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polyadr.cast(), n) }
    }
    pub fn mesh_polynormal(&self) -> &[[f64; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polynormal.cast(), model.nmeshpoly as usize) }
    }
    pub fn mesh_polynormal_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.raw();
        let n = model.nmeshpoly as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polynormal.cast(), n) }
    }
    pub fn mesh_polyvertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polyvertadr.cast(), model.nmeshpoly as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polyvertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshpoly as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polyvertadr.cast(), n) }
    }
    pub fn mesh_polyvertnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polyvertnum.cast(), model.nmeshpoly as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polyvertnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshpoly as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polyvertnum.cast(), n) }
    }
    pub fn mesh_polyvert(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().mesh_polyvert.cast(),
                model.nmeshpolyvert as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polyvert_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshpolyvert as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polyvert.cast(), n) }
    }
    pub fn mesh_polymapadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polymapadr.cast(), model.nmeshvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polymapadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshvert as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polymapadr.cast(), n) }
    }
    pub fn mesh_polymapnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polymapnum.cast(), model.nmeshvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polymapnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshvert as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polymapnum.cast(), n) }
    }
    pub fn mesh_polymap(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mesh_polymap.cast(), model.nmeshpolymap as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mesh_polymap_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmeshpolymap as usize;
        unsafe { slice_mut(self.raw_mut().mesh_polymap.cast(), n) }
    }
    pub fn skin_matid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_matid.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_matid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_matid.cast(), n) }
    }
    pub fn skin_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_group.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_group.cast(), n) }
    }
    pub fn skin_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_rgba.cast(), model.nskin as usize) }
    }
    pub fn skin_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_rgba.cast(), n) }
    }
    pub fn skin_inflate(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_inflate.cast(), model.nskin as usize) }
    }
    pub fn skin_inflate_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_inflate.cast(), n) }
    }
    pub fn skin_vertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_vertadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_vertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_vertadr.cast(), n) }
    }
    pub fn skin_vertnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_vertnum.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_vertnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_vertnum.cast(), n) }
    }
    pub fn skin_texcoordadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_texcoordadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_texcoordadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_texcoordadr.cast(), n) }
    }
    pub fn skin_faceadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_faceadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_faceadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_faceadr.cast(), n) }
    }
    pub fn skin_facenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_facenum.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_facenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_facenum.cast(), n) }
    }
    pub fn skin_boneadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_boneadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_boneadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_boneadr.cast(), n) }
    }
    pub fn skin_bonenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_bonenum.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_bonenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonenum.cast(), n) }
    }
    pub fn skin_vert(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_vert.cast(), model.nskinvert as usize) }
    }
    pub fn skin_vert_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nskinvert as usize;
        unsafe { slice_mut(self.raw_mut().skin_vert.cast(), n) }
    }
    pub fn skin_texcoord(&self) -> &[[f32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_texcoord.cast(), model.nskintexvert as usize) }
    }
    pub fn skin_texcoord_mut(&mut self) -> &mut [[f32; 2]] {
        let model = self.raw();
        let n = model.nskintexvert as usize;
        unsafe { slice_mut(self.raw_mut().skin_texcoord.cast(), n) }
    }
    pub fn skin_face(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_face.cast(), model.nskinface as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_face_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nskinface as usize;
        unsafe { slice_mut(self.raw_mut().skin_face.cast(), n) }
    }
    pub fn skin_bonevertadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_bonevertadr.cast(), model.nskinbone as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_bonevertadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskinbone as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonevertadr.cast(), n) }
    }
    pub fn skin_bonevertnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_bonevertnum.cast(), model.nskinbone as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_bonevertnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskinbone as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonevertnum.cast(), n) }
    }
    pub fn skin_bonebindpos(&self) -> &[[f32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_bonebindpos.cast(), model.nskinbone as usize) }
    }
    pub fn skin_bonebindpos_mut(&mut self) -> &mut [[f32; 3]] {
        let model = self.raw();
        let n = model.nskinbone as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonebindpos.cast(), n) }
    }
    pub fn skin_bonebindquat(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().skin_bonebindquat.cast(),
                model.nskinbone as usize,
            )
        }
    }
    pub fn skin_bonebindquat_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.nskinbone as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonebindquat.cast(), n) }
    }
    pub fn skin_bonebodyid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_bonebodyid.cast(), model.nskinbone as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_bonebodyid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskinbone as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonebodyid.cast(), n) }
    }
    pub fn skin_bonevertid(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().skin_bonevertid.cast(),
                model.nskinbonevert as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_bonevertid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskinbonevert as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonevertid.cast(), n) }
    }
    pub fn skin_bonevertweight(&self) -> &[f32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().skin_bonevertweight.cast(),
                model.nskinbonevert as usize,
            )
        }
    }
    pub fn skin_bonevertweight_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nskinbonevert as usize;
        unsafe { slice_mut(self.raw_mut().skin_bonevertweight.cast(), n) }
    }
    pub fn skin_pathadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().skin_pathadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn skin_pathadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().skin_pathadr.cast(), n) }
    }
    pub fn hfield_size(&self) -> &[[f64; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_size.cast(), model.nhfield as usize) }
    }
    pub fn hfield_size_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().hfield_size.cast(), n) }
    }
    pub fn hfield_nrow(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_nrow.cast(), model.nhfield as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn hfield_nrow_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().hfield_nrow.cast(), n) }
    }
    pub fn hfield_ncol(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_ncol.cast(), model.nhfield as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn hfield_ncol_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().hfield_ncol.cast(), n) }
    }
    pub fn hfield_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_adr.cast(), model.nhfield as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn hfield_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().hfield_adr.cast(), n) }
    }
    pub fn hfield_data(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_data.cast(), model.nhfielddata as usize) }
    }
    pub fn hfield_data_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nhfielddata as usize;
        unsafe { slice_mut(self.raw_mut().hfield_data.cast(), n) }
    }
    pub fn hfield_pathadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().hfield_pathadr.cast(), model.nhfield as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn hfield_pathadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().hfield_pathadr.cast(), n) }
    }
    pub fn tex_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_type.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_type.cast(), n) }
    }
    pub fn tex_colorspace(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_colorspace.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_colorspace_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_colorspace.cast(), n) }
    }
    pub fn tex_height(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_height.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_height_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_height.cast(), n) }
    }
    pub fn tex_width(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_width.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_width_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_width.cast(), n) }
    }
    pub fn tex_nchannel(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_nchannel.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_nchannel_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_nchannel.cast(), n) }
    }
    pub fn tex_adr(&self) -> &[sys::mjtSize] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_adr.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_adr_mut(&mut self) -> &mut [sys::mjtSize] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_adr.cast(), n) }
    }
    pub fn tex_data(&self) -> &[u8] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_data.cast(), model.ntexdata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_data_mut(&mut self) -> &mut [u8] {
        let model = self.raw();
        let n = model.ntexdata as usize;
        unsafe { slice_mut(self.raw_mut().tex_data.cast(), n) }
    }
    pub fn tex_pathadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_pathadr.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_pathadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_pathadr.cast(), n) }
    }
    pub fn tex_contenttypeadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tex_contenttypeadr.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tex_contenttypeadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().tex_contenttypeadr.cast(), n) }
    }
    pub fn mat_texid(&self) -> &[[i32; sys::mjNTEXROLE as usize]] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_texid.cast(), model.nmat as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mat_texid_mut(&mut self) -> &mut [[i32; sys::mjNTEXROLE as usize]] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_texid.cast(), n) }
    }
    pub fn mat_texuniform(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_texuniform.cast(), model.nmat as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mat_texuniform_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_texuniform.cast(), n) }
    }
    pub fn mat_texrepeat(&self) -> &[[f32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_texrepeat.cast(), model.nmat as usize) }
    }
    pub fn mat_texrepeat_mut(&mut self) -> &mut [[f32; 2]] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_texrepeat.cast(), n) }
    }
    pub fn mat_emission(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_emission.cast(), model.nmat as usize) }
    }
    pub fn mat_emission_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_emission.cast(), n) }
    }
    pub fn mat_specular(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_specular.cast(), model.nmat as usize) }
    }
    pub fn mat_specular_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_specular.cast(), n) }
    }
    pub fn mat_shininess(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_shininess.cast(), model.nmat as usize) }
    }
    pub fn mat_shininess_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_shininess.cast(), n) }
    }
    pub fn mat_reflectance(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_reflectance.cast(), model.nmat as usize) }
    }
    pub fn mat_reflectance_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_reflectance.cast(), n) }
    }
    pub fn mat_metallic(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_metallic.cast(), model.nmat as usize) }
    }
    pub fn mat_metallic_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_metallic.cast(), n) }
    }
    pub fn mat_roughness(&self) -> &[f32] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_roughness.cast(), model.nmat as usize) }
    }
    pub fn mat_roughness_mut(&mut self) -> &mut [f32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_roughness.cast(), n) }
    }
    pub fn mat_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().mat_rgba.cast(), model.nmat as usize) }
    }
    pub fn mat_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().mat_rgba.cast(), n) }
    }
    pub fn pair_dim(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_dim.cast(), model.npair as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn pair_dim_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_dim.cast(), n) }
    }
    pub fn pair_geom1(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_geom1.cast(), model.npair as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn pair_geom1_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_geom1.cast(), n) }
    }
    pub fn pair_geom2(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_geom2.cast(), model.npair as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn pair_geom2_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_geom2.cast(), n) }
    }
    pub fn pair_signature(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_signature.cast(), model.npair as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn pair_signature_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_signature.cast(), n) }
    }
    pub fn pair_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_solref.cast(), model.npair as usize) }
    }
    pub fn pair_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_solref.cast(), n) }
    }
    pub fn pair_solreffriction(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_solreffriction.cast(), model.npair as usize) }
    }
    pub fn pair_solreffriction_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_solreffriction.cast(), n) }
    }
    pub fn pair_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_solimp.cast(), model.npair as usize) }
    }
    pub fn pair_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_solimp.cast(), n) }
    }
    pub fn pair_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_margin.cast(), model.npair as usize) }
    }
    pub fn pair_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_margin.cast(), n) }
    }
    pub fn pair_gap(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_gap.cast(), model.npair as usize) }
    }
    pub fn pair_gap_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_gap.cast(), n) }
    }
    pub fn pair_adhesion(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_adhesion.cast(), model.npair as usize) }
    }
    pub fn pair_adhesion_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_adhesion.cast(), n) }
    }
    pub fn pair_friction(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().pair_friction.cast(), model.npair as usize) }
    }
    pub fn pair_friction_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().pair_friction.cast(), n) }
    }
    pub fn exclude_signature(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().exclude_signature.cast(), model.nexclude as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn exclude_signature_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nexclude as usize;
        unsafe { slice_mut(self.raw_mut().exclude_signature.cast(), n) }
    }
    pub fn eq_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_type.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_type.cast(), n) }
    }
    pub fn eq_obj1id(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_obj1id.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_obj1id_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_obj1id.cast(), n) }
    }
    pub fn eq_obj2id(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_obj2id.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_obj2id_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_obj2id.cast(), n) }
    }
    pub fn eq_objtype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_objtype.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_objtype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_objtype.cast(), n) }
    }
    pub fn eq_active0(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_active0.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_active0_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_active0.cast(), n) }
    }
    pub fn eq_solref(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_solref.cast(), model.neq as usize) }
    }
    pub fn eq_solref_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_solref.cast(), n) }
    }
    pub fn eq_solimp(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_solimp.cast(), model.neq as usize) }
    }
    pub fn eq_solimp_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_solimp.cast(), n) }
    }
    pub fn eq_data(&self) -> &[[f64; 12]] {
        let model = self.raw();
        unsafe { slice(self.raw().eq_data.cast(), model.neq as usize) }
    }
    pub fn eq_data_mut(&mut self) -> &mut [[f64; 12]] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_data.cast(), n) }
    }
    pub fn tendon_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_type.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_type.cast(), n) }
    }
    pub fn tendon_tensionref(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_tensionref.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_tensionref_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_tensionref.cast(), n) }
    }
    pub fn tendon_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_adr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_adr.cast(), n) }
    }
    pub fn tendon_num(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_num.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_num_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_num.cast(), n) }
    }
    pub fn tendon_capadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_capadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_capadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_capadr.cast(), n) }
    }
    pub fn tendon_capnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_capnum.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_capnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_capnum.cast(), n) }
    }
    pub fn tendon_slipadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_slipadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_slipadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_slipadr.cast(), n) }
    }
    pub fn tendon_matid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_matid.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_matid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_matid.cast(), n) }
    }
    pub fn tendon_actuatorid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_actuatorid.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_actuatorid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_actuatorid.cast(), n) }
    }
    pub fn tendon_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_group.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_group.cast(), n) }
    }
    pub fn tendon_plasticadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_plasticadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_plasticadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_plasticadr.cast(), n) }
    }
    pub fn tendon_treenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_treenum.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_treenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_treenum.cast(), n) }
    }
    pub fn tendon_treeid(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_treeid.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_treeid_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_treeid.cast(), n) }
    }
    pub fn ten_J_rownnz(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().ten_J_rownnz.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn ten_J_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_J_rownnz.cast(), n) }
    }
    pub fn ten_J_rowadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().ten_J_rowadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn ten_J_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_J_rowadr.cast(), n) }
    }
    pub fn ten_J_colind(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().ten_J_colind.cast(), model.nJten as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn ten_J_colind_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nJten as usize;
        unsafe { slice_mut(self.raw_mut().ten_J_colind.cast(), n) }
    }
    pub fn tendon_limited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_limited.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_limited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_limited.cast(), n) }
    }
    pub fn tendon_actfrclimited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().tendon_actfrclimited.cast(),
                model.ntendon as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_actfrclimited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_actfrclimited.cast(), n) }
    }
    pub fn tendon_width(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_width.cast(), model.ntendon as usize) }
    }
    pub fn tendon_width_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_width.cast(), n) }
    }
    pub fn tendon_solref_lim(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_solref_lim.cast(), model.ntendon as usize) }
    }
    pub fn tendon_solref_lim_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_solref_lim.cast(), n) }
    }
    pub fn tendon_solimp_lim(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_solimp_lim.cast(), model.ntendon as usize) }
    }
    pub fn tendon_solimp_lim_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_solimp_lim.cast(), n) }
    }
    pub fn tendon_solref_fri(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_solref_fri.cast(), model.ntendon as usize) }
    }
    pub fn tendon_solref_fri_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_solref_fri.cast(), n) }
    }
    pub fn tendon_solimp_fri(&self) -> &[[f64; 5]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_solimp_fri.cast(), model.ntendon as usize) }
    }
    pub fn tendon_solimp_fri_mut(&mut self) -> &mut [[f64; 5]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_solimp_fri.cast(), n) }
    }
    pub fn tendon_range(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_range.cast(), model.ntendon as usize) }
    }
    pub fn tendon_range_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_range.cast(), n) }
    }
    pub fn tendon_actfrcrange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_actfrcrange.cast(), model.ntendon as usize) }
    }
    pub fn tendon_actfrcrange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_actfrcrange.cast(), n) }
    }
    pub fn tendon_margin(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_margin.cast(), model.ntendon as usize) }
    }
    pub fn tendon_margin_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_margin.cast(), n) }
    }
    pub fn tendon_stiffness(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_stiffness.cast(), model.ntendon as usize) }
    }
    pub fn tendon_stiffness_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_stiffness.cast(), n) }
    }
    pub fn tendon_stiffnesspoly(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().tendon_stiffnesspoly.cast(),
                model.ntendon as usize,
            )
        }
    }
    pub fn tendon_stiffnesspoly_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_stiffnesspoly.cast(), n) }
    }
    pub fn tendon_damping(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_damping.cast(), model.ntendon as usize) }
    }
    pub fn tendon_damping_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_damping.cast(), n) }
    }
    pub fn tendon_dampingpoly(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_dampingpoly.cast(), model.ntendon as usize) }
    }
    pub fn tendon_dampingpoly_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_dampingpoly.cast(), n) }
    }
    pub fn tendon_armature(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_armature.cast(), model.ntendon as usize) }
    }
    pub fn tendon_armature_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_armature.cast(), n) }
    }
    pub fn tendon_frictionloss(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().tendon_frictionloss.cast(),
                model.ntendon as usize,
            )
        }
    }
    pub fn tendon_frictionloss_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_frictionloss.cast(), n) }
    }
    pub fn tendon_lengthspring(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().tendon_lengthspring.cast(),
                model.ntendon as usize,
            )
        }
    }
    pub fn tendon_lengthspring_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_lengthspring.cast(), n) }
    }
    pub fn tendon_springyield(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_springyield.cast(), model.ntendon as usize) }
    }
    pub fn tendon_springyield_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_springyield.cast(), n) }
    }
    pub fn tendon_length0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_length0.cast(), model.ntendon as usize) }
    }
    pub fn tendon_length0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_length0.cast(), n) }
    }
    pub fn tendon_invweight0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_invweight0.cast(), model.ntendon as usize) }
    }
    pub fn tendon_invweight0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_invweight0.cast(), n) }
    }
    pub fn tendon_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().tendon_user.cast(),
                model.ntendon as usize * model.nuser_tendon as usize,
            )
        }
    }
    pub fn tendon_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntendon as usize * model.nuser_tendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_user.cast(), n) }
    }
    pub fn tendon_rgba(&self) -> &[[f32; 4]] {
        let model = self.raw();
        unsafe { slice(self.raw().tendon_rgba.cast(), model.ntendon as usize) }
    }
    pub fn tendon_rgba_mut(&mut self) -> &mut [[f32; 4]] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_rgba.cast(), n) }
    }
    pub fn wrap_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().wrap_type.cast(), model.nwrap as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn wrap_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_type.cast(), n) }
    }
    pub fn wrap_objid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().wrap_objid.cast(), model.nwrap as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn wrap_objid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_objid.cast(), n) }
    }
    pub fn wrap_prm(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().wrap_prm.cast(), model.nwrap as usize) }
    }
    pub fn wrap_prm_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_prm.cast(), n) }
    }
    pub fn wrap_capstan(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().wrap_capstan.cast(), model.nwrap as usize) }
    }
    pub fn wrap_capstan_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_capstan.cast(), n) }
    }
    pub fn cap_tendonid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().cap_tendonid.cast(), model.ncap as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn cap_tendonid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncap as usize;
        unsafe { slice_mut(self.raw_mut().cap_tendonid.cast(), n) }
    }
    pub fn actuator_trntype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_trntype.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_trntype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_trntype.cast(), n) }
    }
    pub fn actuator_dyntype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_dyntype.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_dyntype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_dyntype.cast(), n) }
    }
    pub fn actuator_gaintype(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_gaintype.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_gaintype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_gaintype.cast(), n) }
    }
    pub fn actuator_biastype(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_biastype.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_biastype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_biastype.cast(), n) }
    }
    pub fn actuator_ctrladr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_ctrladr.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_ctrladr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_ctrladr.cast(), n) }
    }
    pub fn actuator_ctrlnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_ctrlnum.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_ctrlnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_ctrlnum.cast(), n) }
    }
    pub fn actuator_ctrlspec(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_ctrlspec.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_ctrlspec_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_ctrlspec.cast(), n) }
    }
    pub fn actuator_outadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_outadr.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_outadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_outadr.cast(), n) }
    }
    pub fn actuator_outnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_outnum.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_outnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_outnum.cast(), n) }
    }
    pub fn actuator_actadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_actadr.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_actadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_actadr.cast(), n) }
    }
    pub fn actuator_actnum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_actnum.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_actnum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_actnum.cast(), n) }
    }
    pub fn actuator_trnid(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_trnid.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_trnid_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_trnid.cast(), n) }
    }
    pub fn actuator_cranklength(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_cranklength.cast(),
                model.nactuator as usize,
            )
        }
    }
    pub fn actuator_cranklength_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_cranklength.cast(), n) }
    }
    pub fn actuator_dynprm(&self) -> &[[f64; 10]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_dynprm.cast(), model.nactuator as usize) }
    }
    pub fn actuator_dynprm_mut(&mut self) -> &mut [[f64; 10]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_dynprm.cast(), n) }
    }
    pub fn actuator_gainprm(&self) -> &[[f64; 10]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_gainprm.cast(), model.nactuator as usize) }
    }
    pub fn actuator_gainprm_mut(&mut self) -> &mut [[f64; 10]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_gainprm.cast(), n) }
    }
    pub fn actuator_biasprm(&self) -> &[[f64; 10]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_biasprm.cast(), model.nactuator as usize) }
    }
    pub fn actuator_biasprm_mut(&mut self) -> &mut [[f64; 10]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_biasprm.cast(), n) }
    }
    pub fn actuator_actlimited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_actlimited.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_actlimited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_actlimited.cast(), n) }
    }
    pub fn actuator_actrange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_actrange.cast(),
                model.nactuator as usize,
            )
        }
    }
    pub fn actuator_actrange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_actrange.cast(), n) }
    }
    pub fn actuator_actearly(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_actearly.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_actearly_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_actearly.cast(), n) }
    }
    pub fn actuator_history(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_history.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_history_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_history.cast(), n) }
    }
    pub fn actuator_historyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_historyadr.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_historyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_historyadr.cast(), n) }
    }
    pub fn actuator_delay(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_delay.cast(), model.nactuator as usize) }
    }
    pub fn actuator_delay_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_delay.cast(), n) }
    }
    pub fn actuator_damping(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_damping.cast(), model.nactuator as usize) }
    }
    pub fn actuator_damping_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_damping.cast(), n) }
    }
    pub fn actuator_dampingpoly(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_dampingpoly.cast(),
                model.nactuator as usize,
            )
        }
    }
    pub fn actuator_dampingpoly_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_dampingpoly.cast(), n) }
    }
    pub fn actuator_armature(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_armature.cast(),
                model.nactuator as usize,
            )
        }
    }
    pub fn actuator_armature_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_armature.cast(), n) }
    }
    pub fn actuator_group(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_group.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_group_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_group.cast(), n) }
    }
    pub fn actuator_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_user.cast(),
                model.nactuator as usize * model.nuser_actuator as usize,
            )
        }
    }
    pub fn actuator_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nactuator as usize * model.nuser_actuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_user.cast(), n) }
    }
    pub fn actuator_plugin(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_plugin.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_plugin_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_plugin.cast(), n) }
    }
    pub fn actuator_forcelimited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_forcelimited.cast(),
                model.nactuator as usize,
            )
        }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_forcelimited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_forcelimited.cast(), n) }
    }
    pub fn actuator_forcerange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().actuator_forcerange.cast(),
                model.nactuator as usize,
            )
        }
    }
    pub fn actuator_forcerange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().actuator_forcerange.cast(), n) }
    }
    pub fn actuator_ctrllimited(&self) -> &[sys::mjtBool] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_ctrllimited.cast(), model.nu as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn actuator_ctrllimited_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.raw();
        let n = model.nu as usize;
        unsafe { slice_mut(self.raw_mut().actuator_ctrllimited.cast(), n) }
    }
    pub fn actuator_ctrlrange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_ctrlrange.cast(), model.nu as usize) }
    }
    pub fn actuator_ctrlrange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nu as usize;
        unsafe { slice_mut(self.raw_mut().actuator_ctrlrange.cast(), n) }
    }
    pub fn actuator_gear(&self) -> &[[f64; 6]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_gear.cast(), model.nout as usize) }
    }
    pub fn actuator_gear_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_gear.cast(), n) }
    }
    pub fn actuator_acc0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_acc0.cast(), model.nout as usize) }
    }
    pub fn actuator_acc0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_acc0.cast(), n) }
    }
    pub fn actuator_length0(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_length0.cast(), model.nout as usize) }
    }
    pub fn actuator_length0_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_length0.cast(), n) }
    }
    pub fn actuator_lengthrange(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().actuator_lengthrange.cast(), model.nout as usize) }
    }
    pub fn actuator_lengthrange_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_lengthrange.cast(), n) }
    }
    pub fn sensor_type(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_type.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_type_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_type.cast(), n) }
    }
    pub fn sensor_datatype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_datatype.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_datatype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_datatype.cast(), n) }
    }
    pub fn sensor_needstage(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_needstage.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_needstage_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_needstage.cast(), n) }
    }
    pub fn sensor_objtype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_objtype.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_objtype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_objtype.cast(), n) }
    }
    pub fn sensor_objid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_objid.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_objid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_objid.cast(), n) }
    }
    pub fn sensor_reftype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_reftype.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_reftype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_reftype.cast(), n) }
    }
    pub fn sensor_refid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_refid.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_refid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_refid.cast(), n) }
    }
    pub fn sensor_intprm(&self) -> &[[i32; 3]] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_intprm.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_intprm_mut(&mut self) -> &mut [[i32; 3]] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_intprm.cast(), n) }
    }
    pub fn sensor_dim(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_dim.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_dim_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_dim.cast(), n) }
    }
    pub fn sensor_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_adr.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_adr.cast(), n) }
    }
    pub fn sensor_cutoff(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_cutoff.cast(), model.nsensor as usize) }
    }
    pub fn sensor_cutoff_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_cutoff.cast(), n) }
    }
    pub fn sensor_noise(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_noise.cast(), model.nsensor as usize) }
    }
    pub fn sensor_noise_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_noise.cast(), n) }
    }
    pub fn sensor_history(&self) -> &[[i32; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_history.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_history_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_history.cast(), n) }
    }
    pub fn sensor_historyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_historyadr.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_historyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_historyadr.cast(), n) }
    }
    pub fn sensor_delay(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_delay.cast(), model.nsensor as usize) }
    }
    pub fn sensor_delay_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_delay.cast(), n) }
    }
    pub fn sensor_interval(&self) -> &[[f64; 2]] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_interval.cast(), model.nsensor as usize) }
    }
    pub fn sensor_interval_mut(&mut self) -> &mut [[f64; 2]] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_interval.cast(), n) }
    }
    pub fn sensor_user(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().sensor_user.cast(),
                model.nsensor as usize * model.nuser_sensor as usize,
            )
        }
    }
    pub fn sensor_user_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nsensor as usize * model.nuser_sensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_user.cast(), n) }
    }
    pub fn sensor_plugin(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().sensor_plugin.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn sensor_plugin_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().sensor_plugin.cast(), n) }
    }
    pub fn plugin(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().plugin.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin.cast(), n) }
    }
    pub fn plugin_stateadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().plugin_stateadr.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_stateadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin_stateadr.cast(), n) }
    }
    pub fn plugin_statenum(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().plugin_statenum.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_statenum_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin_statenum.cast(), n) }
    }
    pub fn plugin_attr(&self) -> &[c_char] {
        let model = self.raw();
        unsafe { slice(self.raw().plugin_attr.cast(), model.npluginattr as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_attr_mut(&mut self) -> &mut [c_char] {
        let model = self.raw();
        let n = model.npluginattr as usize;
        unsafe { slice_mut(self.raw_mut().plugin_attr.cast(), n) }
    }
    pub fn plugin_attradr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().plugin_attradr.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_attradr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin_attradr.cast(), n) }
    }
    pub fn numeric_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().numeric_adr.cast(), model.nnumeric as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn numeric_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nnumeric as usize;
        unsafe { slice_mut(self.raw_mut().numeric_adr.cast(), n) }
    }
    pub fn numeric_size(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().numeric_size.cast(), model.nnumeric as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn numeric_size_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nnumeric as usize;
        unsafe { slice_mut(self.raw_mut().numeric_size.cast(), n) }
    }
    pub fn numeric_data(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().numeric_data.cast(), model.nnumericdata as usize) }
    }
    pub fn numeric_data_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nnumericdata as usize;
        unsafe { slice_mut(self.raw_mut().numeric_data.cast(), n) }
    }
    pub fn text_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().text_adr.cast(), model.ntext as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn text_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntext as usize;
        unsafe { slice_mut(self.raw_mut().text_adr.cast(), n) }
    }
    pub fn text_size(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().text_size.cast(), model.ntext as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn text_size_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntext as usize;
        unsafe { slice_mut(self.raw_mut().text_size.cast(), n) }
    }
    pub fn text_data(&self) -> &[c_char] {
        let model = self.raw();
        unsafe { slice(self.raw().text_data.cast(), model.ntextdata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn text_data_mut(&mut self) -> &mut [c_char] {
        let model = self.raw();
        let n = model.ntextdata as usize;
        unsafe { slice_mut(self.raw_mut().text_data.cast(), n) }
    }
    pub fn tuple_adr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tuple_adr.cast(), model.ntuple as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tuple_adr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntuple as usize;
        unsafe { slice_mut(self.raw_mut().tuple_adr.cast(), n) }
    }
    pub fn tuple_size(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tuple_size.cast(), model.ntuple as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tuple_size_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntuple as usize;
        unsafe { slice_mut(self.raw_mut().tuple_size.cast(), n) }
    }
    pub fn tuple_objtype(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tuple_objtype.cast(), model.ntupledata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tuple_objtype_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntupledata as usize;
        unsafe { slice_mut(self.raw_mut().tuple_objtype.cast(), n) }
    }
    pub fn tuple_objid(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().tuple_objid.cast(), model.ntupledata as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tuple_objid_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntupledata as usize;
        unsafe { slice_mut(self.raw_mut().tuple_objid.cast(), n) }
    }
    pub fn tuple_objprm(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().tuple_objprm.cast(), model.ntupledata as usize) }
    }
    pub fn tuple_objprm_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.ntupledata as usize;
        unsafe { slice_mut(self.raw_mut().tuple_objprm.cast(), n) }
    }
    pub fn key_time(&self) -> &[f64] {
        let model = self.raw();
        unsafe { slice(self.raw().key_time.cast(), model.nkey as usize) }
    }
    pub fn key_time_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize;
        unsafe { slice_mut(self.raw_mut().key_time.cast(), n) }
    }
    pub fn key_qpos(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_qpos.cast(),
                model.nkey as usize * model.nq as usize,
            )
        }
    }
    pub fn key_qpos_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nq as usize;
        unsafe { slice_mut(self.raw_mut().key_qpos.cast(), n) }
    }
    pub fn key_qvel(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_qvel.cast(),
                model.nkey as usize * model.nv as usize,
            )
        }
    }
    pub fn key_qvel_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nv as usize;
        unsafe { slice_mut(self.raw_mut().key_qvel.cast(), n) }
    }
    pub fn key_act(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_act.cast(),
                model.nkey as usize * model.na as usize,
            )
        }
    }
    pub fn key_act_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.na as usize;
        unsafe { slice_mut(self.raw_mut().key_act.cast(), n) }
    }
    pub fn key_mpos(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_mpos.cast(),
                model.nkey as usize * model.nmocap as usize * 3,
            )
        }
    }
    pub fn key_mpos_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nmocap as usize * 3;
        unsafe { slice_mut(self.raw_mut().key_mpos.cast(), n) }
    }
    pub fn key_mquat(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_mquat.cast(),
                model.nkey as usize * model.nmocap as usize * 4,
            )
        }
    }
    pub fn key_mquat_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nmocap as usize * 4;
        unsafe { slice_mut(self.raw_mut().key_mquat.cast(), n) }
    }
    pub fn key_ctrl(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_ctrl.cast(),
                model.nkey as usize * model.nu as usize,
            )
        }
    }
    pub fn key_ctrl_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nu as usize;
        unsafe { slice_mut(self.raw_mut().key_ctrl.cast(), n) }
    }
    pub fn key_plastic(&self) -> &[f64] {
        let model = self.raw();
        unsafe {
            slice(
                self.raw().key_plastic.cast(),
                model.nkey as usize * model.nplastic as usize,
            )
        }
    }
    pub fn key_plastic_mut(&mut self) -> &mut [f64] {
        let model = self.raw();
        let n = model.nkey as usize * model.nplastic as usize;
        unsafe { slice_mut(self.raw_mut().key_plastic.cast(), n) }
    }
    pub fn name_bodyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_bodyadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_bodyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().name_bodyadr.cast(), n) }
    }
    pub fn name_jntadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_jntadr.cast(), model.njnt as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_jntadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().name_jntadr.cast(), n) }
    }
    pub fn name_geomadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_geomadr.cast(), model.ngeom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_geomadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().name_geomadr.cast(), n) }
    }
    pub fn name_siteadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_siteadr.cast(), model.nsite as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_siteadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().name_siteadr.cast(), n) }
    }
    pub fn name_camadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_camadr.cast(), model.ncam as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_camadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().name_camadr.cast(), n) }
    }
    pub fn name_lightadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_lightadr.cast(), model.nlight as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_lightadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().name_lightadr.cast(), n) }
    }
    pub fn name_flexadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_flexadr.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_flexadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().name_flexadr.cast(), n) }
    }
    pub fn name_meshadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_meshadr.cast(), model.nmesh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_meshadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmesh as usize;
        unsafe { slice_mut(self.raw_mut().name_meshadr.cast(), n) }
    }
    pub fn name_skinadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_skinadr.cast(), model.nskin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_skinadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nskin as usize;
        unsafe { slice_mut(self.raw_mut().name_skinadr.cast(), n) }
    }
    pub fn name_hfieldadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_hfieldadr.cast(), model.nhfield as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_hfieldadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nhfield as usize;
        unsafe { slice_mut(self.raw_mut().name_hfieldadr.cast(), n) }
    }
    pub fn name_texadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_texadr.cast(), model.ntex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_texadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntex as usize;
        unsafe { slice_mut(self.raw_mut().name_texadr.cast(), n) }
    }
    pub fn name_matadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_matadr.cast(), model.nmat as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_matadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nmat as usize;
        unsafe { slice_mut(self.raw_mut().name_matadr.cast(), n) }
    }
    pub fn name_pairadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_pairadr.cast(), model.npair as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_pairadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.npair as usize;
        unsafe { slice_mut(self.raw_mut().name_pairadr.cast(), n) }
    }
    pub fn name_excludeadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_excludeadr.cast(), model.nexclude as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_excludeadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nexclude as usize;
        unsafe { slice_mut(self.raw_mut().name_excludeadr.cast(), n) }
    }
    pub fn name_eqadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_eqadr.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_eqadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().name_eqadr.cast(), n) }
    }
    pub fn name_tendonadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_tendonadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_tendonadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().name_tendonadr.cast(), n) }
    }
    pub fn name_actuatoradr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_actuatoradr.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_actuatoradr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().name_actuatoradr.cast(), n) }
    }
    pub fn name_sensoradr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_sensoradr.cast(), model.nsensor as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_sensoradr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nsensor as usize;
        unsafe { slice_mut(self.raw_mut().name_sensoradr.cast(), n) }
    }
    pub fn name_numericadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_numericadr.cast(), model.nnumeric as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_numericadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nnumeric as usize;
        unsafe { slice_mut(self.raw_mut().name_numericadr.cast(), n) }
    }
    pub fn name_textadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_textadr.cast(), model.ntext as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_textadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntext as usize;
        unsafe { slice_mut(self.raw_mut().name_textadr.cast(), n) }
    }
    pub fn name_tupleadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_tupleadr.cast(), model.ntuple as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_tupleadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.ntuple as usize;
        unsafe { slice_mut(self.raw_mut().name_tupleadr.cast(), n) }
    }
    pub fn name_keyadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_keyadr.cast(), model.nkey as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_keyadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nkey as usize;
        unsafe { slice_mut(self.raw_mut().name_keyadr.cast(), n) }
    }
    pub fn name_pluginadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().name_pluginadr.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn name_pluginadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().name_pluginadr.cast(), n) }
    }
    pub fn names(&self) -> &[c_char] {
        let model = self.raw();
        unsafe { slice(self.raw().names.cast(), model.nnames as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn names_mut(&mut self) -> &mut [c_char] {
        let model = self.raw();
        let n = model.nnames as usize;
        unsafe { slice_mut(self.raw_mut().names.cast(), n) }
    }
    pub fn names_map(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().names_map.cast(), model.nnames_map as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn names_map_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nnames_map as usize;
        unsafe { slice_mut(self.raw_mut().names_map.cast(), n) }
    }
    pub fn paths(&self) -> &[c_char] {
        let model = self.raw();
        unsafe { slice(self.raw().paths.cast(), model.npaths as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn paths_mut(&mut self) -> &mut [c_char] {
        let model = self.raw();
        let n = model.npaths as usize;
        unsafe { slice_mut(self.raw_mut().paths.cast(), n) }
    }
    pub fn B_rownnz(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().B_rownnz.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn B_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().B_rownnz.cast(), n) }
    }
    pub fn B_rowadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().B_rowadr.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn B_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().B_rowadr.cast(), n) }
    }
    pub fn B_colind(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().B_colind.cast(), model.nB as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn B_colind_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nB as usize;
        unsafe { slice_mut(self.raw_mut().B_colind.cast(), n) }
    }
    pub fn M_rownnz(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().M_rownnz.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn M_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().M_rownnz.cast(), n) }
    }
    pub fn M_rowadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().M_rowadr.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn M_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().M_rowadr.cast(), n) }
    }
    pub fn M_colind(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().M_colind.cast(), model.nC as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn M_colind_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().M_colind.cast(), n) }
    }
    pub fn mapM2M(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mapM2M.cast(), model.nC as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mapM2M_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().mapM2M.cast(), n) }
    }
    pub fn D_rownnz(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().D_rownnz.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn D_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().D_rownnz.cast(), n) }
    }
    pub fn D_rowadr(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().D_rowadr.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn D_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().D_rowadr.cast(), n) }
    }
    pub fn D_diag(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().D_diag.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn D_diag_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().D_diag.cast(), n) }
    }
    pub fn D_colind(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().D_colind.cast(), model.nD as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn D_colind_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nD as usize;
        unsafe { slice_mut(self.raw_mut().D_colind.cast(), n) }
    }
    pub fn mapM2D(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mapM2D.cast(), model.nD as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mapM2D_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nD as usize;
        unsafe { slice_mut(self.raw_mut().mapM2D.cast(), n) }
    }
    pub fn mapD2M(&self) -> &[i32] {
        let model = self.raw();
        unsafe { slice(self.raw().mapD2M.cast(), model.nC as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn mapD2M_mut(&mut self) -> &mut [i32] {
        let model = self.raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().mapD2M.cast(), n) }
    }
}

impl Data {
    pub fn qpos(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qpos.cast(), model.nq as usize) }
    }
    pub fn qpos_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nq as usize;
        unsafe { slice_mut(self.raw_mut().qpos.cast(), n) }
    }
    pub fn qvel(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qvel.cast(), model.nv as usize) }
    }
    pub fn qvel_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qvel.cast(), n) }
    }
    pub fn act(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().act.cast(), model.na as usize) }
    }
    pub fn act_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.na as usize;
        unsafe { slice_mut(self.raw_mut().act.cast(), n) }
    }
    pub fn history(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().history.cast(), model.nhistory as usize) }
    }
    pub fn history_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nhistory as usize;
        unsafe { slice_mut(self.raw_mut().history.cast(), n) }
    }
    pub fn plastic(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().plastic.cast(), model.nplastic as usize) }
    }
    pub fn plastic_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nplastic as usize;
        unsafe { slice_mut(self.raw_mut().plastic.cast(), n) }
    }
    pub fn qacc_warmstart(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qacc_warmstart.cast(), model.nv as usize) }
    }
    pub fn qacc_warmstart_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qacc_warmstart.cast(), n) }
    }
    pub fn plugin_state(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().plugin_state.cast(), model.npluginstate as usize) }
    }
    pub fn plugin_state_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.npluginstate as usize;
        unsafe { slice_mut(self.raw_mut().plugin_state.cast(), n) }
    }
    pub fn ctrl(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ctrl.cast(), model.nu as usize) }
    }
    pub fn ctrl_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nu as usize;
        unsafe { slice_mut(self.raw_mut().ctrl.cast(), n) }
    }
    pub fn qfrc_applied(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_applied.cast(), model.nv as usize) }
    }
    pub fn qfrc_applied_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_applied.cast(), n) }
    }
    pub fn xfrc_applied(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xfrc_applied.cast(), model.nbody as usize) }
    }
    pub fn xfrc_applied_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xfrc_applied.cast(), n) }
    }
    pub fn eq_active(&self) -> &[sys::mjtBool] {
        let model = self.model().raw();
        unsafe { slice(self.raw().eq_active.cast(), model.neq as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn eq_active_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.model().raw();
        let n = model.neq as usize;
        unsafe { slice_mut(self.raw_mut().eq_active.cast(), n) }
    }
    pub fn mocap_pos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().mocap_pos.cast(), model.nmocap as usize) }
    }
    pub fn mocap_pos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nmocap as usize;
        unsafe { slice_mut(self.raw_mut().mocap_pos.cast(), n) }
    }
    pub fn mocap_quat(&self) -> &[[f64; 4]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().mocap_quat.cast(), model.nmocap as usize) }
    }
    pub fn mocap_quat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.model().raw();
        let n = model.nmocap as usize;
        unsafe { slice_mut(self.raw_mut().mocap_quat.cast(), n) }
    }
    pub fn qacc(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qacc.cast(), model.nv as usize) }
    }
    pub fn qacc_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qacc.cast(), n) }
    }
    pub fn act_dot(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().act_dot.cast(), model.na as usize) }
    }
    pub fn act_dot_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.na as usize;
        unsafe { slice_mut(self.raw_mut().act_dot.cast(), n) }
    }
    pub fn userdata(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().userdata.cast(), model.nuserdata as usize) }
    }
    pub fn userdata_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nuserdata as usize;
        unsafe { slice_mut(self.raw_mut().userdata.cast(), n) }
    }
    pub fn sensordata(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().sensordata.cast(), model.nsensordata as usize) }
    }
    pub fn sensordata_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nsensordata as usize;
        unsafe { slice_mut(self.raw_mut().sensordata.cast(), n) }
    }
    pub fn tree_asleep(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().tree_asleep.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_asleep_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_asleep.cast(), n) }
    }
    pub fn plugin(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().plugin.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin.cast(), n) }
    }
    pub fn plugin_data(&self) -> &[usize] {
        let model = self.model().raw();
        unsafe { slice(self.raw().plugin_data.cast(), model.nplugin as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn plugin_data_mut(&mut self) -> &mut [usize] {
        let model = self.model().raw();
        let n = model.nplugin as usize;
        unsafe { slice_mut(self.raw_mut().plugin_data.cast(), n) }
    }
    pub fn xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xpos.cast(), model.nbody as usize) }
    }
    pub fn xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xpos.cast(), n) }
    }
    pub fn xquat(&self) -> &[[f64; 4]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xquat.cast(), model.nbody as usize) }
    }
    pub fn xquat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xquat.cast(), n) }
    }
    pub fn xmat(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xmat.cast(), model.nbody as usize) }
    }
    pub fn xmat_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xmat.cast(), n) }
    }
    pub fn xipos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xipos.cast(), model.nbody as usize) }
    }
    pub fn xipos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xipos.cast(), n) }
    }
    pub fn xiquat(&self) -> &[[f64; 4]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xiquat.cast(), model.nbody as usize) }
    }
    pub fn xiquat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().xiquat.cast(), n) }
    }
    pub fn ximat(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ximat.cast(), model.nbody as usize) }
    }
    pub fn ximat_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().ximat.cast(), n) }
    }
    pub fn xanchor(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xanchor.cast(), model.njnt as usize) }
    }
    pub fn xanchor_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().xanchor.cast(), n) }
    }
    pub fn xaxis(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().xaxis.cast(), model.njnt as usize) }
    }
    pub fn xaxis_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.njnt as usize;
        unsafe { slice_mut(self.raw_mut().xaxis.cast(), n) }
    }
    pub fn geom_xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().geom_xpos.cast(), model.ngeom as usize) }
    }
    pub fn geom_xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_xpos.cast(), n) }
    }
    pub fn geom_xquat(&self) -> &[[f64; 4]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().geom_xquat.cast(), model.ngeom as usize) }
    }
    pub fn geom_xquat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.model().raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_xquat.cast(), n) }
    }
    pub fn geom_xmat(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().geom_xmat.cast(), model.ngeom as usize) }
    }
    pub fn geom_xmat_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.ngeom as usize;
        unsafe { slice_mut(self.raw_mut().geom_xmat.cast(), n) }
    }
    pub fn site_xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().site_xpos.cast(), model.nsite as usize) }
    }
    pub fn site_xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_xpos.cast(), n) }
    }
    pub fn site_xquat(&self) -> &[[f64; 4]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().site_xquat.cast(), model.nsite as usize) }
    }
    pub fn site_xquat_mut(&mut self) -> &mut [[f64; 4]] {
        let model = self.model().raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_xquat.cast(), n) }
    }
    pub fn site_xmat(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().site_xmat.cast(), model.nsite as usize) }
    }
    pub fn site_xmat_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.nsite as usize;
        unsafe { slice_mut(self.raw_mut().site_xmat.cast(), n) }
    }
    pub fn cam_xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cam_xpos.cast(), model.ncam as usize) }
    }
    pub fn cam_xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_xpos.cast(), n) }
    }
    pub fn cam_xmat(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cam_xmat.cast(), model.ncam as usize) }
    }
    pub fn cam_xmat_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.ncam as usize;
        unsafe { slice_mut(self.raw_mut().cam_xmat.cast(), n) }
    }
    pub fn light_xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().light_xpos.cast(), model.nlight as usize) }
    }
    pub fn light_xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_xpos.cast(), n) }
    }
    pub fn light_xdir(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().light_xdir.cast(), model.nlight as usize) }
    }
    pub fn light_xdir_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nlight as usize;
        unsafe { slice_mut(self.raw_mut().light_xdir.cast(), n) }
    }
    pub fn subtree_com(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().subtree_com.cast(), model.nbody as usize) }
    }
    pub fn subtree_com_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().subtree_com.cast(), n) }
    }
    pub fn cdof(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cdof.cast(), model.nv as usize) }
    }
    pub fn cdof_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().cdof.cast(), n) }
    }
    pub fn cinert(&self) -> &[[f64; 10]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cinert.cast(), model.nbody as usize) }
    }
    pub fn cinert_mut(&mut self) -> &mut [[f64; 10]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().cinert.cast(), n) }
    }
    pub fn flexvert_xpos(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexvert_xpos.cast(), model.nflexvert as usize) }
    }
    pub fn flexvert_xpos_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flexvert_xpos.cast(), n) }
    }
    pub fn flexelem_aabb(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexelem_aabb.cast(), model.nflexelem as usize) }
    }
    pub fn flexelem_aabb_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nflexelem as usize;
        unsafe { slice_mut(self.raw_mut().flexelem_aabb.cast(), n) }
    }
    pub fn flexelem_krot(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe {
            slice(
                self.raw().flexelem_krot.cast(),
                model.nflexstiffness as usize,
            )
        }
    }
    pub fn flexelem_krot_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nflexstiffness as usize;
        unsafe { slice_mut(self.raw_mut().flexelem_krot.cast(), n) }
    }
    pub fn flex_hessian_valid(&self) -> &[sys::mjtBool] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flex_hessian_valid.cast(), model.nflex as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flex_hessian_valid_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.model().raw();
        let n = model.nflex as usize;
        unsafe { slice_mut(self.raw_mut().flex_hessian_valid.cast(), n) }
    }
    pub fn flexvert_hessian(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexvert_hessian.cast(), model.nflexvert as usize) }
    }
    pub fn flexvert_hessian_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flexvert_hessian.cast(), n) }
    }
    pub fn flexedge_hessian(&self) -> &[[f64; 9]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexedge_hessian.cast(), model.nflexedge as usize) }
    }
    pub fn flexedge_hessian_mut(&mut self) -> &mut [[f64; 9]] {
        let model = self.model().raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_hessian.cast(), n) }
    }
    pub fn flexedge_J(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexedge_J.cast(), model.nJfe as usize) }
    }
    pub fn flexedge_J_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nJfe as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_J.cast(), n) }
    }
    pub fn flexedge_length(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexedge_length.cast(), model.nflexedge as usize) }
    }
    pub fn flexedge_length_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_length.cast(), n) }
    }
    pub fn bvh_aabb_dyn(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().bvh_aabb_dyn.cast(), model.nbvhdynamic as usize) }
    }
    pub fn bvh_aabb_dyn_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbvhdynamic as usize;
        unsafe { slice_mut(self.raw_mut().bvh_aabb_dyn.cast(), n) }
    }
    pub fn flexvert_lambda(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexvert_lambda.cast(), model.nflexvert as usize) }
    }
    pub fn flexvert_lambda_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flexvert_lambda.cast(), n) }
    }
    pub fn flexvert_conage(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().flexvert_conage.cast(), model.nflexvert as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn flexvert_conage_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nflexvert as usize;
        unsafe { slice_mut(self.raw_mut().flexvert_conage.cast(), n) }
    }
    pub fn ten_wrapadr(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_wrapadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn ten_wrapadr_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_wrapadr.cast(), n) }
    }
    pub fn ten_wrapnum(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_wrapnum.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn ten_wrapnum_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_wrapnum.cast(), n) }
    }
    pub fn ten_J(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_J.cast(), model.nJten as usize) }
    }
    pub fn ten_J_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nJten as usize;
        unsafe { slice_mut(self.raw_mut().ten_J.cast(), n) }
    }
    pub fn ten_Jslip(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_Jslip.cast(), model.nJtenslip as usize) }
    }
    pub fn ten_Jslip_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nJtenslip as usize;
        unsafe { slice_mut(self.raw_mut().ten_Jslip.cast(), n) }
    }
    pub fn ten_length(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_length.cast(), model.ntendon as usize) }
    }
    pub fn ten_length_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_length.cast(), n) }
    }
    pub fn wrap_obj(&self) -> &[[i32; 2]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().wrap_obj.cast(), model.nwrap as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn wrap_obj_mut(&mut self) -> &mut [[i32; 2]] {
        let model = self.model().raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_obj.cast(), n) }
    }
    pub fn wrap_xpos(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().wrap_xpos.cast(), model.nwrap as usize) }
    }
    pub fn wrap_xpos_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nwrap as usize;
        unsafe { slice_mut(self.raw_mut().wrap_xpos.cast(), n) }
    }
    pub fn cap_beta(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cap_beta.cast(), model.ncap as usize) }
    }
    pub fn cap_beta_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ncap as usize;
        unsafe { slice_mut(self.raw_mut().cap_beta.cast(), n) }
    }
    pub fn cap_weight(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cap_weight.cast(), model.ncap as usize) }
    }
    pub fn cap_weight_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ncap as usize;
        unsafe { slice_mut(self.raw_mut().cap_weight.cast(), n) }
    }
    pub fn actuator_length(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().actuator_length.cast(), model.nout as usize) }
    }
    pub fn actuator_length_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_length.cast(), n) }
    }
    pub fn moment_rownnz(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().moment_rownnz.cast(), model.nout as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn moment_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().moment_rownnz.cast(), n) }
    }
    pub fn moment_rowadr(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().moment_rowadr.cast(), model.nout as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn moment_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().moment_rowadr.cast(), n) }
    }
    pub fn moment_colind(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().moment_colind.cast(), model.nJmom as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn moment_colind_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nJmom as usize;
        unsafe { slice_mut(self.raw_mut().moment_colind.cast(), n) }
    }
    pub fn actuator_moment(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().actuator_moment.cast(), model.nJmom as usize) }
    }
    pub fn actuator_moment_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nJmom as usize;
        unsafe { slice_mut(self.raw_mut().actuator_moment.cast(), n) }
    }
    pub fn crb(&self) -> &[[f64; 10]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().crb.cast(), model.nbody as usize) }
    }
    pub fn crb_mut(&mut self) -> &mut [[f64; 10]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().crb.cast(), n) }
    }
    pub fn M(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().M.cast(), model.nC as usize) }
    }
    pub fn M_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().M.cast(), n) }
    }
    pub fn qLD(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qLD.cast(), model.nC as usize) }
    }
    pub fn qLD_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().qLD.cast(), n) }
    }
    pub fn qLDiagInv(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qLDiagInv.cast(), model.nv as usize) }
    }
    pub fn qLDiagInv_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qLDiagInv.cast(), n) }
    }
    pub fn bvh_active(&self) -> &[sys::mjtBool] {
        let model = self.model().raw();
        unsafe { slice(self.raw().bvh_active.cast(), model.nbvh as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn bvh_active_mut(&mut self) -> &mut [sys::mjtBool] {
        let model = self.model().raw();
        let n = model.nbvh as usize;
        unsafe { slice_mut(self.raw_mut().bvh_active.cast(), n) }
    }
    pub fn tree_awake(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().tree_awake.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_awake_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_awake.cast(), n) }
    }
    pub fn body_awake(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().body_awake.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_awake_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_awake.cast(), n) }
    }
    pub fn body_awake_ind(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().body_awake_ind.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn body_awake_ind_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().body_awake_ind.cast(), n) }
    }
    pub fn parent_awake_ind(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().parent_awake_ind.cast(), model.nbody as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn parent_awake_ind_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().parent_awake_ind.cast(), n) }
    }
    pub fn dof_awake_ind(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().dof_awake_ind.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_awake_ind_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_awake_ind.cast(), n) }
    }
    pub fn flexedge_velocity(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe {
            slice(
                self.raw().flexedge_velocity.cast(),
                model.nflexedge as usize,
            )
        }
    }
    pub fn flexedge_velocity_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nflexedge as usize;
        unsafe { slice_mut(self.raw_mut().flexedge_velocity.cast(), n) }
    }
    pub fn ten_velocity(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_velocity.cast(), model.ntendon as usize) }
    }
    pub fn ten_velocity_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_velocity.cast(), n) }
    }
    pub fn actuator_velocity(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().actuator_velocity.cast(), model.nout as usize) }
    }
    pub fn actuator_velocity_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_velocity.cast(), n) }
    }
    pub fn cvel(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cvel.cast(), model.nbody as usize) }
    }
    pub fn cvel_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().cvel.cast(), n) }
    }
    pub fn cdof_dot(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cdof_dot.cast(), model.nv as usize) }
    }
    pub fn cdof_dot_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().cdof_dot.cast(), n) }
    }
    pub fn qfrc_bias(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_bias.cast(), model.nv as usize) }
    }
    pub fn qfrc_bias_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_bias.cast(), n) }
    }
    pub fn qfrc_spring(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_spring.cast(), model.nv as usize) }
    }
    pub fn qfrc_spring_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_spring.cast(), n) }
    }
    pub fn qfrc_damper(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_damper.cast(), model.nv as usize) }
    }
    pub fn qfrc_damper_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_damper.cast(), n) }
    }
    pub fn qfrc_gravcomp(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_gravcomp.cast(), model.nv as usize) }
    }
    pub fn qfrc_gravcomp_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_gravcomp.cast(), n) }
    }
    pub fn qfrc_fluid(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_fluid.cast(), model.nv as usize) }
    }
    pub fn qfrc_fluid_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_fluid.cast(), n) }
    }
    pub fn qfrc_adhesion(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_adhesion.cast(), model.nv as usize) }
    }
    pub fn qfrc_adhesion_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_adhesion.cast(), n) }
    }
    pub fn qfrc_passive(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_passive.cast(), model.nv as usize) }
    }
    pub fn qfrc_passive_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_passive.cast(), n) }
    }
    pub fn subtree_linvel(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().subtree_linvel.cast(), model.nbody as usize) }
    }
    pub fn subtree_linvel_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().subtree_linvel.cast(), n) }
    }
    pub fn subtree_angmom(&self) -> &[[f64; 3]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().subtree_angmom.cast(), model.nbody as usize) }
    }
    pub fn subtree_angmom_mut(&mut self) -> &mut [[f64; 3]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().subtree_angmom.cast(), n) }
    }
    pub fn qH(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qH.cast(), model.nC as usize) }
    }
    pub fn qH_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().qH.cast(), n) }
    }
    pub fn qHDiagInv(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qHDiagInv.cast(), model.nv as usize) }
    }
    pub fn qHDiagInv_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qHDiagInv.cast(), n) }
    }
    pub fn qDeriv(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qDeriv.cast(), model.nD as usize) }
    }
    pub fn qDeriv_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nD as usize;
        unsafe { slice_mut(self.raw_mut().qDeriv.cast(), n) }
    }
    pub fn qLU(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qLU.cast(), model.nD as usize) }
    }
    pub fn qLU_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nD as usize;
        unsafe { slice_mut(self.raw_mut().qLU.cast(), n) }
    }
    pub fn actuator_force(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().actuator_force.cast(), model.nout as usize) }
    }
    pub fn actuator_force_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nout as usize;
        unsafe { slice_mut(self.raw_mut().actuator_force.cast(), n) }
    }
    pub fn qfrc_actuator(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_actuator.cast(), model.nv as usize) }
    }
    pub fn qfrc_actuator_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_actuator.cast(), n) }
    }
    pub fn qfrc_smooth(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_smooth.cast(), model.nv as usize) }
    }
    pub fn qfrc_smooth_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_smooth.cast(), n) }
    }
    pub fn qacc_smooth(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qacc_smooth.cast(), model.nv as usize) }
    }
    pub fn qacc_smooth_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qacc_smooth.cast(), n) }
    }
    pub fn ten_tref(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().ten_tref.cast(), model.ntendon as usize) }
    }
    pub fn ten_tref_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().ten_tref.cast(), n) }
    }
    pub fn qfrc_constraint(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_constraint.cast(), model.nv as usize) }
    }
    pub fn qfrc_constraint_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_constraint.cast(), n) }
    }
    pub fn qfrc_inverse(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().qfrc_inverse.cast(), model.nv as usize) }
    }
    pub fn qfrc_inverse_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().qfrc_inverse.cast(), n) }
    }
    pub fn cacc(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cacc.cast(), model.nbody as usize) }
    }
    pub fn cacc_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().cacc.cast(), n) }
    }
    pub fn cfrc_int(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cfrc_int.cast(), model.nbody as usize) }
    }
    pub fn cfrc_int_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().cfrc_int.cast(), n) }
    }
    pub fn cfrc_ext(&self) -> &[[f64; 6]] {
        let model = self.model().raw();
        unsafe { slice(self.raw().cfrc_ext.cast(), model.nbody as usize) }
    }
    pub fn cfrc_ext_mut(&mut self) -> &mut [[f64; 6]] {
        let model = self.model().raw();
        let n = model.nbody as usize;
        unsafe { slice_mut(self.raw_mut().cfrc_ext.cast(), n) }
    }
    pub fn contact(&self) -> &[sys::mjContact] {
        unsafe { slice(self.raw().contact.cast(), self.raw().ncon as usize) }
    }
    pub fn efc_type(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_type.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_id(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_id.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_J_rownnz(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_J_rownnz.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_J_rowadr(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_J_rowadr.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_J_rowsuper(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_J_rowsuper.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_J_colind(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_J_colind.cast(), self.raw().nJ as usize) }
    }
    pub fn efc_J(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_J.cast(), self.raw().nJ as usize) }
    }
    pub fn efc_pos(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_pos.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_margin(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_margin.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_frictionloss(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_frictionloss.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_diagA(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_diagA.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_KBIP(&self) -> &[[f64; 4]] {
        unsafe { slice(self.raw().efc_KBIP.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_D(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_D.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_R(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_R.cast(), self.raw().nefc as usize) }
    }
    pub fn tendon_efcadr(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().tendon_efcadr.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tendon_efcadr_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().tendon_efcadr.cast(), n) }
    }
    pub fn efc_vel(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_vel.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_aref(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_aref.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_b(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_b.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_state(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_state.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_force(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_force.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_Y_rownnz(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_Y_rownnz.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_Y_rowadr(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_Y_rowadr.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_Y_colind(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_Y_colind.cast(), self.raw().nY as usize) }
    }
    pub fn efc_Y(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_Y.cast(), self.raw().nY as usize) }
    }
    pub fn efc_AR_rownnz(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_AR_rownnz.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_AR_rowadr(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_AR_rowadr.cast(), self.raw().nefc as usize) }
    }
    pub fn efc_AR_colind(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_AR_colind.cast(), self.raw().nA as usize) }
    }
    pub fn efc_AR(&self) -> &[f64] {
        unsafe { slice(self.raw().efc_AR.cast(), self.raw().nA as usize) }
    }
    pub fn tree_island(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().tree_island.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn tree_island_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().tree_island.cast(), n) }
    }
    pub fn island_ntree(&self) -> &[i32] {
        unsafe { slice(self.raw().island_ntree.cast(), self.raw().nisland as usize) }
    }
    pub fn island_itreeadr(&self) -> &[i32] {
        unsafe {
            slice(
                self.raw().island_itreeadr.cast(),
                self.raw().nisland as usize,
            )
        }
    }
    pub fn map_itree2tree(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().map_itree2tree.cast(), model.ntree as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn map_itree2tree_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntree as usize;
        unsafe { slice_mut(self.raw_mut().map_itree2tree.cast(), n) }
    }
    pub fn dof_island(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().dof_island.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn dof_island_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().dof_island.cast(), n) }
    }
    pub fn island_nv(&self) -> &[i32] {
        unsafe { slice(self.raw().island_nv.cast(), self.raw().nisland as usize) }
    }
    pub fn island_idofadr(&self) -> &[i32] {
        unsafe {
            slice(
                self.raw().island_idofadr.cast(),
                self.raw().nisland as usize,
            )
        }
    }
    pub fn island_dofadr(&self) -> &[i32] {
        unsafe { slice(self.raw().island_dofadr.cast(), self.raw().nisland as usize) }
    }
    pub fn map_dof2idof(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().map_dof2idof.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn map_dof2idof_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().map_dof2idof.cast(), n) }
    }
    pub fn map_idof2dof(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().map_idof2dof.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn map_idof2dof_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().map_idof2dof.cast(), n) }
    }
    pub fn ifrc_smooth(&self) -> &[f64] {
        unsafe { slice(self.raw().ifrc_smooth.cast(), self.raw().nidof as usize) }
    }
    pub fn iacc_smooth(&self) -> &[f64] {
        unsafe { slice(self.raw().iacc_smooth.cast(), self.raw().nidof as usize) }
    }
    pub fn iacc(&self) -> &[f64] {
        unsafe { slice(self.raw().iacc.cast(), self.raw().nidof as usize) }
    }
    pub fn efc_island(&self) -> &[i32] {
        unsafe { slice(self.raw().efc_island.cast(), self.raw().nefc as usize) }
    }
    pub fn island_ne(&self) -> &[i32] {
        unsafe { slice(self.raw().island_ne.cast(), self.raw().nisland as usize) }
    }
    pub fn island_nf(&self) -> &[i32] {
        unsafe { slice(self.raw().island_nf.cast(), self.raw().nisland as usize) }
    }
    pub fn island_nefc(&self) -> &[i32] {
        unsafe { slice(self.raw().island_nefc.cast(), self.raw().nisland as usize) }
    }
    pub fn island_iefcadr(&self) -> &[i32] {
        unsafe {
            slice(
                self.raw().island_iefcadr.cast(),
                self.raw().nisland as usize,
            )
        }
    }
    pub fn map_efc2iefc(&self) -> &[i32] {
        unsafe { slice(self.raw().map_efc2iefc.cast(), self.raw().nefc as usize) }
    }
    pub fn map_iefc2efc(&self) -> &[i32] {
        unsafe { slice(self.raw().map_iefc2efc.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_type(&self) -> &[i32] {
        unsafe { slice(self.raw().iefc_type.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_id(&self) -> &[i32] {
        unsafe { slice(self.raw().iefc_id.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_frictionloss(&self) -> &[f64] {
        unsafe {
            slice(
                self.raw().iefc_frictionloss.cast(),
                self.raw().nefc as usize,
            )
        }
    }
    pub fn iefc_D(&self) -> &[f64] {
        unsafe { slice(self.raw().iefc_D.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_R(&self) -> &[f64] {
        unsafe { slice(self.raw().iefc_R.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_aref(&self) -> &[f64] {
        unsafe { slice(self.raw().iefc_aref.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_state(&self) -> &[i32] {
        unsafe { slice(self.raw().iefc_state.cast(), self.raw().nefc as usize) }
    }
    pub fn iefc_force(&self) -> &[f64] {
        unsafe { slice(self.raw().iefc_force.cast(), self.raw().nefc as usize) }
    }
    pub fn ifrc_constraint(&self) -> &[f64] {
        unsafe { slice(self.raw().ifrc_constraint.cast(), self.raw().nidof as usize) }
    }
    pub fn efm_c(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_c.cast(), model.nv as usize) }
    }
    pub fn efm_c_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_c.cast(), n) }
    }
    pub fn efm_diag(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_diag.cast(), model.nv as usize) }
    }
    pub fn efm_diag_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_diag.cast(), n) }
    }
    pub fn efm_ck(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_ck.cast(), model.nv as usize) }
    }
    pub fn efm_ck_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_ck.cast(), n) }
    }
    pub fn efm_sdiag(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_sdiag.cast(), model.nv as usize) }
    }
    pub fn efm_sdiag_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_sdiag.cast(), n) }
    }
    pub fn efm_fluid(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_fluid.cast(), model.nC as usize) }
    }
    pub fn efm_fluid_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nC as usize;
        unsafe { slice_mut(self.raw_mut().efm_fluid.cast(), n) }
    }
    pub fn efm_tid(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_tid.cast(), model.ntendon as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn efm_tid_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().efm_tid.cast(), n) }
    }
    pub fn efm_ts(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_ts.cast(), model.ntendon as usize) }
    }
    pub fn efm_ts_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().efm_ts.cast(), n) }
    }
    pub fn efm_tk(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_tk.cast(), model.ntendon as usize) }
    }
    pub fn efm_tk_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.ntendon as usize;
        unsafe { slice_mut(self.raw_mut().efm_tk.cast(), n) }
    }
    pub fn efm_aid(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_aid.cast(), model.nactuator as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn efm_aid_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().efm_aid.cast(), n) }
    }
    pub fn efm_as(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_as.cast(), model.nactuator as usize) }
    }
    pub fn efm_as_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().efm_as.cast(), n) }
    }
    pub fn efm_ak(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_ak.cast(), model.nactuator as usize) }
    }
    pub fn efm_ak_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nactuator as usize;
        unsafe { slice_mut(self.raw_mut().efm_ak.cast(), n) }
    }
    pub fn efm_ca(&self) -> &[f64] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_ca.cast(), model.nv as usize) }
    }
    pub fn efm_ca_mut(&mut self) -> &mut [f64] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_ca.cast(), n) }
    }
    pub fn efm_K_rownnz(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_K_rownnz.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn efm_K_rownnz_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_K_rownnz.cast(), n) }
    }
    pub fn efm_K_rowadr(&self) -> &[i32] {
        let model = self.model().raw();
        unsafe { slice(self.raw().efm_K_rowadr.cast(), model.nv as usize) }
    }
    /// # Safety
    /// MuJoCo trusts these: they must stay valid for the model.
    pub unsafe fn efm_K_rowadr_mut(&mut self) -> &mut [i32] {
        let model = self.model().raw();
        let n = model.nv as usize;
        unsafe { slice_mut(self.raw_mut().efm_K_rowadr.cast(), n) }
    }
    pub fn efm_K_colind(&self) -> &[i32] {
        unsafe { slice(self.raw().efm_K_colind.cast(), self.raw().nefmK as usize) }
    }
    pub fn efm_K_val(&self) -> &[f64] {
        unsafe { slice(self.raw().efm_K_val.cast(), self.raw().nefmK as usize) }
    }
    pub fn efm_dofid(&self) -> &[i32] {
        unsafe { slice(self.raw().efm_dofid.cast(), self.raw().nefmdof as usize) }
    }
    pub fn efm_con_ind(&self) -> &[i32] {
        unsafe { slice(self.raw().efm_con_ind.cast(), self.raw().nefmcon as usize) }
    }
    pub fn efm_con_val(&self) -> &[f64] {
        unsafe { slice(self.raw().efm_con_val.cast(), self.raw().nefmcon as usize) }
    }
    pub fn efm_conK(&self) -> &[f64] {
        unsafe { slice(self.raw().efm_conK.cast(), self.raw().nefmconK as usize) }
    }
    pub fn efm_L(&self) -> &[f64] {
        unsafe { slice(self.raw().efm_L.cast(), self.raw().nefmL as usize) }
    }
}
