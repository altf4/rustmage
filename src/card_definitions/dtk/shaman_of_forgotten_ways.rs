pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(
                    9,
                    &[ChoiceColor::Green, ChoiceColor::Green],
                )),
                &[Instruction::SetEachPlayersLifeToCount(
                    CountFilter::controlled(CREATURE_KIND),
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
