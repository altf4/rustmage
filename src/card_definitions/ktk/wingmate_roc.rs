pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfEnters,
                guard: StepGuard::Attacked,
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(19312),
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacks,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
