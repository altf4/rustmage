pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        adventure_identity: Some("Oakhame Ranger // Bring Back"),
        adventure_spell: Some(Card::from_catalogue_id(10579)),
        cost_alternatives: &[
            ManaCost {
                colored: [3, 0, 0, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 2, 0],
                generic: 0,
            },
            ManaCost {
                colored: [1, 0, 0, 0, 3, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 4, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Controller,
            power: 1,
            toughness: 1,
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
