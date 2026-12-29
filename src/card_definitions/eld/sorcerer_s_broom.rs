pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            },
            own_turn: false,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::copy_tokens(Subject::Source, 1),
        ],
    )],
    ..CardRules::EMPTY
};
