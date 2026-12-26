const RESTRICTED_RED: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::Fixed([0, 0, 0, 1, 0, 0]),
    quality: &ManaQuality {
        restriction: ManaRestriction::SpellSubtypeAny(&["Elemental", "Chandra"]),
        spell_bonus: ManaSpellBonus::None,
        retention: ManaRetention::Step,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(RESTRICTED_RED)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
