// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation("Ally")),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(5)),
            &[Instruction::create_tokens(Card::from_catalogue_id(5272), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
