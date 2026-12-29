pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::exile_and_play_this_turn(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(7493), 1)],
        )
    }],
    ..CardRules::EMPTY
};
