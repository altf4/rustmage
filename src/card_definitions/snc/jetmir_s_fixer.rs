const FIXER_COST: Mana = [0, 0, 0, 1, 1, 0];
const PUT_COUNTER: Instruction =
    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1);
const TEMPORARY_GROWTH: Instruction = Instruction::grow(Subject::Source, 1, 1);

const BASE_ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: FIXER_COST,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::IfActivationManaSpent {
                condition: ActivationManaCondition::Treasure,
                skip: 2,
            },
            PUT_COUNTER,
            Instruction::Skip(1),
            TEMPORARY_GROWTH,
        ],
        ..BASE_ABILITY
    }],
    ..CardRules::EMPTY
};
