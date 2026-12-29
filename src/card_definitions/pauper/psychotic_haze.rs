pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageControlled {
            players: Some(PlayerSet::Each),
            controllers: PlayerSet::Each,
            kinds: 1,
            amount: AmountValue::Fixed(1),
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        })],
    }],
    ..CardRules::EMPTY
};
