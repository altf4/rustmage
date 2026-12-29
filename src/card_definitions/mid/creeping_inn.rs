pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardLinked,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::DrainLifeScaled(AmountValue::LinkedExileCardsOfKinds(CREATURE_KIND)),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PhaseOut(Subject::Source)],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
