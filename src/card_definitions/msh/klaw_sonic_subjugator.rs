// Direct full Oracle behavior: the victim reveals before the controller chooses.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::RevealTargetHandSubsetDiscard(
            AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
            ]),
        )],
    }],
    ..CardRules::EMPTY
};
