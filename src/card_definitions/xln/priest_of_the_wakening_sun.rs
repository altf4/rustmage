pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::MayRevealHandSubtype {
                subtype: "Dinosaur",
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2]))
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Dinosaur"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
