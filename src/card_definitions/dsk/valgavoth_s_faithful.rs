pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
