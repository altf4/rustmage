// Complete typed modes: zero, four singles and six unordered pairs.
const ARTIFACT: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(ARTIFACT_KIND));
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND));
const ENCHANTMENT: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND));
const LAND: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Choose no modes",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Artifact",
            targets: TargetPlan::Single(ARTIFACT),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Creature",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Enchantment",
            targets: TargetPlan::Single(ENCHANTMENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Land",
            targets: TargetPlan::Single(LAND),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Artifact and creature",
            targets: TargetPlan::Groups(&[ARTIFACT, CREATURE]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
        SpellMode {
            text: "Artifact and enchantment",
            targets: TargetPlan::Groups(&[ARTIFACT, ENCHANTMENT]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
        SpellMode {
            text: "Artifact and land",
            targets: TargetPlan::Groups(&[ARTIFACT, LAND]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
        SpellMode {
            text: "Creature and enchantment",
            targets: TargetPlan::Groups(&[CREATURE, ENCHANTMENT]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
        SpellMode {
            text: "Creature and land",
            targets: TargetPlan::Groups(&[CREATURE, LAND]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
        SpellMode {
            text: "Enchantment and land",
            targets: TargetPlan::Groups(&[ENCHANTMENT, LAND]),
            program: &[Instruction::all_targets(TargetMove::Hand)],
        },
    ]),
    mode_counts: Some(&[0, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
