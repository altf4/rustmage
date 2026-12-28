const PRODUCED: Mana = [0, 0, 0, 1, 0, 2];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter {
                    source_only: true,
                    ..SacrificeFilter::CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(PRODUCED))],
    }],
    ..CardRules::EMPTY
};
