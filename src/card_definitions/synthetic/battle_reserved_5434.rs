const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const PERMANENT: TargetSpec = TargetSpec::one(object(0));
const NO_OVERRIDES: crate::engine::CopyOverrides = crate::engine::CopyOverrides {
    name: None,
    legendary: None,
    kinds: None,
    types: None,
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, PERMANENT, CREATURE]),
        &[
            Instruction::BecomeCopy(InPlaceCopySpec {
                recipient_group: Some(0),
                blueprint_group: 1,
                overrides: NO_OVERRIDES,
                add_kinds: 1,
                base: Some((2, 2)),
                next_turn: false,
            }),
            Instruction::BecomeCopy(InPlaceCopySpec {
                recipient_group: Some(0),
                blueprint_group: 2,
                overrides: NO_OVERRIDES,
                add_kinds: 0,
                base: None,
                next_turn: false,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
