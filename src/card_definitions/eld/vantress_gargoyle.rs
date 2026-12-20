const ATTACK: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::Expression {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Graveyard,
            relation: 1,
            kind: 0,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: true,
        }),
        minimum: Some(7),
        maximum: None,
    }),
};
const BLOCK: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: false,
    block: true,
    unless: Some(StepGuard::Threshold {
        value: StepValue::Hand,
        minimum: Some(4),
        maximum: None,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(0, ATTACK)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(1, BLOCK)],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(1))],
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        combat_restriction: Some(ATTACK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
