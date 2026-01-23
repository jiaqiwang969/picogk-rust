# Coding for Engineers（中文版整理 / Rust 移植）

说明：
- 参考教材（英文）：https://picogk.org/coding-for-engineers/TOC.html
- 参考源码（C#，本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers`
- 本仓库的 Rust 生态总览：`doc/PROJECT_OVERVIEW.md`

目标：
1) 一章一章阅读教材，整理我们自己的中文版笔记（不是逐字翻译，偏“工程师视角”的解释）
2) 将教材中的 C# 示例代码迁移为 Rust 版本，并适配本仓库的 crates 结构
3) 在迁移过程中对照/补齐 PicoGK Rust API 的缺口，并逐步优化实现与文档

## 已完成章节

- 第 2 章：TeslaRoadster（类/实例状态 + “默认参数”的 Rust 写法）→ `chapter_02_tesla_roadster.md`
- 第 5 章：抽象类/继承（C#）→ trait + 组合（Rust）→ `chapter_05_inheritance_trait.md`
- 第 6 章：Interface（C#）→ trait（Rust）与“多接口实现”→ `chapter_06_interfaces_trait.md`
- 第 7 章：Composition（组合 / “has-a” 关系）→ `chapter_07_composition_has_a.md`
- 第 8 章：Random Lattice（随机梁路径）与球体求交 → `chapter_08_random_lattice_intersection.md`
- 第 10 章：Fixtures（夹具建模）→ `chapter_10_fixtures.md`
- 第 11 章：Fixture Maker（带安装孔的夹具）→ `chapter_11_fixture_maker.md`
- 第 12 章：Fixture Maker（公差与小特征处理）→ `chapter_12_fixture_maker_tolerance_small_features.md`
- 第 13 章：MakeBeams（从点阵梁生成“管道”）→ `chapter_13_make_beams_lattice_pipe.md`
- 第 14 章（节选）：PressureVessel（从“流体体积”生成壳体）→ `chapter_14_pressure_vessel_shell_from_fluid.md`
- 第 14 章（节选）：Manifold（ProjectZSlice + 法兰 + Trim）→ `chapter_14_manifold_projectzslice_flange_trim.md`
- 第 14 章（节选）：LatticePainting（用体素步长“画”一条曲线）→ `chapter_14_lattice_painting_voxel_step_curve.md`
- 第 15 章（节选）：BoxShape（手写 Mesh + PolyLine 辅助线）→ `chapter_15_boxshape_mesh_polyline.md`
- 第 15 章（节选）：BoxPyramid（手工加三角面：从“开口盒”到“金字塔顶”）→ `chapter_15_boxpyramid_addtriangles.md`
- 第 15 章（节选）：ShowTransformedBox（用矩阵缩放“基元盒子”）→ `chapter_15_transformed_box_matrix_scale.md`
- 第 15 章（节选）：ShowBoxesInCircles（CreateWorld / 面向目标点的世界矩阵）→ `chapter_15_boxes_in_circles_world_matrix.md`
- 第 16 章（节选）：QuadSubdivision（四边形细分 + 高斯调制）→ `chapter_16_quad_subdivision_gauss.md`
- 第 16 章（节选）：QuadSubdivision（RunSimple：四边形细分 + 网格点标记）→ `chapter_16_quad_subdivision_simple.md`
- 第 16 章（节选）：QuadSubdivision（RunImage：用图像调制网格高度）→ `chapter_16_quad_subdivision_image.md`
- 第 17 章：Surface Modulation（用“高度场”调制盒子六个面）→ `chapter_17_modulated_box_surface_modulation.md`
- 第 18 章：BaseCylinder（两条轮廓放样 + 表面正弦调制）→ `chapter_18_base_cylinder_surface_modulation.md`
- 第 19 章：Implicits（自定义 SDF → Voxels；IntersectImplicit 叠加 Gyroid）→ `chapter_19_implicits_sphere_gyroid.md`
