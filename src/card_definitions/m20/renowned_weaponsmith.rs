const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colorless(2),
                quality: &ManaQuality::restricted(
                    ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation,
                ),
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
            },
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[
                    SearchFilter::Name("Heart-Piercer Bow"),
                    SearchFilter::Name("Vial of Dragonfire"),
                ]),
                1,
            ))],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
