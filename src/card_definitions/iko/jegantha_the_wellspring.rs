pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([1, 1, 1, 1, 1, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::Nongeneric,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        companion: Some(CompanionCondition::UniqueManaSymbols),
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 4,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
