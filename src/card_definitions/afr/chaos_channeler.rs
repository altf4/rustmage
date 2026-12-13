const ROLL: Instruction = Instruction::RollDice(DiceRollSpec::D20);

const fn band(minimum: i64, maximum: i64) -> Instruction {
    Instruction::IfDieResult {
        minimum,
        maximum,
        skip: 1,
    }
}

const fn impulse(amount: u16) -> Instruction {
    Instruction::ExileTopPlay {
        amount,
        next_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            ROLL,
            band(1, 9),
            impulse(1),
            band(10, 19),
            impulse(2),
            band(20, 20),
            impulse(3),
        ],
    }],
    ..CardRules::EMPTY
};
