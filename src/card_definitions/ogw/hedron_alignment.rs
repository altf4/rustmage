pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may(2),
            Instruction::RevealHandCheckOwnedName {
                name: "Hedron Alignment",
                skip: 1,
            },
            Instruction::WinGame,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
