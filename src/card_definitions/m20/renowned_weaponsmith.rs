const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 2]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::ArtifactSpellOrArtifactActivation,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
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
