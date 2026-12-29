const BONUS: Stats = Stats {
    power: 2,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::AttachedToSource,
                ..DepartureRule::CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(2),
                Instruction::AnimateSourceWithoutEquipment(AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                    base: Some((2, 1)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::Permanent,
                }),
                Instruction::GrantSourcePermanentTrigger(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
        },
    ],
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
