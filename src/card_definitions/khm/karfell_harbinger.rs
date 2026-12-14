pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 0, 0, 0, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::ForetellOrInstantSorcery,
                retention: ManaRetention::Step,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
    }],
    ..CardRules::EMPTY
};
