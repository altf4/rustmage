pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Cloak a card from your hand.",
                targets: TargetPlan::NONE,
                program: &[Instruction::CloakFromHand],
            },
            SpellMode {
                text: "Put a +1/+1 counter on each colorless creature you control.",
                targets: TargetPlan::NONE,
                program: &[Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::YOUR_CREATURES,
                    predicates: &[TargetPredicate::ColorCount(ColorCount::Exactly(0))],
                    effect: BattlefieldGroupEffect::AddCounters {
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Fixed(1),
                        remember: false,
                    },
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
