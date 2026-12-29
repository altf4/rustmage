pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ChooseHalf {
            kind: EffectChoiceKind::SacrificeCreaturesExceptSubtype("God"),
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::SacrificedByAny {
                filter: SacrificeFilter::OTHER_CREATURE,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
