pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Vampire")),
            })],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::create_tokens(Card(5346), 1)],
        ),
    ],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            2,
            ActivationGenericReduction::Stat {
                value: StatValue::Count(CountFilter {
                    subtype: Some("Vampire"),
                    ..CountFilter::controlled(0)
                }),
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
