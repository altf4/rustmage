// Restricted power-scaled mana and one private simultaneous all-permanent deployment.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        })]),
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    10,
                    &[ChoiceColor::Red, ChoiceColor::Green],
                )),
                &[Instruction::DeployHandPermanents],
            )
        },
    ],
    extras: &CardExtras {
        exhaust_mask: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
