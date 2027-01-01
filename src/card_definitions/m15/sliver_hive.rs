pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Sliver")),
        })]),
        ActivatedAbility {
            guard: ActivationGuard::ControlSubtypeAny(&["Sliver"]),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(5)),
                &[Instruction::create_tokens(Card::from_catalogue_id(5295), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
