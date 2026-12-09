const IN_YOUR_GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVEYARD_PERMANENT: TargetRule = TargetRule::Union(&[
    TargetRule::Filtered {
        base: &IN_YOUR_GRAVEYARD,
        predicate: &TargetPredicate::Kinds(1),
    },
    TargetRule::Filtered {
        base: &IN_YOUR_GRAVEYARD,
        predicate: &TargetPredicate::Kinds(256),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(2)),
                Instruction::MayExileDepartedSource { skip: 1 },
                Instruction::ExileDepartedSourceReflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(GRAVEYARD_PERMANENT)),
            program: &[Instruction::TopLibrary],
        },
    ],
    ..CardRules::EMPTY
};
