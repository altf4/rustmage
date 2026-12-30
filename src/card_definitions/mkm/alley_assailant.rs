pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::gain_life(3),
        ],
    }],
    extras: &CardExtras {
        disguise_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
