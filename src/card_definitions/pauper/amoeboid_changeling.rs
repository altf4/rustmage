pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::ChangeCreatureTypesUntilEndTurn {
                subject: Subject::Targets,
                types: CREATURE_TYPES,
                additional: true,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::ChangeCreatureTypesUntilEndTurn {
                subject: Subject::Targets,
                types: &[],
                additional: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
