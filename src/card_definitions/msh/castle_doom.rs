// Complete direct typed Oracle behavior; exact spell-only mana and shared named token.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpell),
        })]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                    tap: true,
                    ..ActivationCost::mana(generic(3))
                },
                &[Instruction::create_tokens(Card::MshDoombotToken, 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
