pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility {
            guard: ActivationGuard::SubtypeEnteredUnderYourControl(&[
                "Bird", "Frog", "Otter", "Rat",
            ]),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::BLUE),
                &[Instruction::surveil(2)],
            )
        },
    ],
    ..CardRules::EMPTY
};
