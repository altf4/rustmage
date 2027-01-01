pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
