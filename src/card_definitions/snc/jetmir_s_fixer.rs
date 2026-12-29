const FIXER_COST: Mana = [0, 0, 0, 1, 1, 0];
const PUT_COUNTER: Instruction =
    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1);
const TEMPORARY_GROWTH: Instruction = Instruction::grow(Subject::Source, 1, 1);

const BASE_ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost {
            generic: 0,
            colored: FIXER_COST,
        }),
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
