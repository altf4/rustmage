// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::GREEN),
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::TRAMPLE,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(5, &[ChoiceColor::White])),
            &[Instruction::create_tokens(
                Card::from_catalogue_id(11680),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
