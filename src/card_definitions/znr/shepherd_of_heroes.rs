const PARTY: AmountValue = AmountValue::Stat(StatValue::PartySize);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Sum(&[PARTY, PARTY]),
        )],
    }],
    ..CardRules::EMPTY
};
