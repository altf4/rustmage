const ROLL: Instruction = Instruction::RollDice(DiceRollSpec::D20);

const fn band(minimum: i64, maximum: i64) -> Instruction {
    Instruction::IfDieResult {
        minimum,
        maximum,
        skip: 1,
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
            Instruction::exile_and_play_this_turn(1),
            band(10, 19),
            Instruction::exile_and_play_this_turn(2),
            band(20, 20),
            Instruction::exile_and_play_this_turn(3),
        ],
    }],
    ..CardRules::EMPTY
};
