pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::mill(PlayerSet::Targeted, 3),
            Instruction::ExileTargetGraveyardForWaterbend,
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
