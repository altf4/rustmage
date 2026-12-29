const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        },
        StaticAbilityFragment::AttachmentActivation {
            ability: 2,
            tap_attachment: false,
        },
    ],
}];
const EQUIP: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::YOUR_CREATURE),
    program: &[Instruction::AttachSource],
    sorcery: true,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GRANTS,
    activated: &[
        EQUIP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
            sorcery: false,
            ..EQUIP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 8,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Discover(AmountValue::Fixed(10))],
            sorcery: false,
            ..EQUIP
        },
    ],
    ..CardRules::EMPTY
};
