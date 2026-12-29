pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreaturePowerAtLeast(5),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Untap(Subject::Source),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: 31,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellsOrActivations),
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
