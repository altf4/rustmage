pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Creature,
            amount: SpellReductionAmount::FaceDownCreature(1),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::TurnSourceFaceDown],
    }],
    ..CardRules::EMPTY
};
