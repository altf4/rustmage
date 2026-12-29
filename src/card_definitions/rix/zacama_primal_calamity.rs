// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    keywords: Keywords::VIGILANCE
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                kinds: 2,
                ..BattlefieldFilter::YOURS
            }]),
            BattlefieldGroupEffect::UNTAP,
        )],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::damage(3)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(object(16 | 32)),
            program: &[Instruction::Destroy],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::gain_life(3)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
