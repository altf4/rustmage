pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::SacrificeCostPower,
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
