const ROLL: Instruction = Instruction::RollDice(DiceRollSpec::D20);

const fn band(minimum: i64, maximum: i64) -> Instruction {
    Instruction::IfDieResult {
        minimum,
        maximum,
        skip: 1,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::damage(5),
            ROLL,
            band(1, 9),
            Instruction::damage_players(PlayerSet::Each, 2),
            band(10, 20),
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    ),
    ..CardRules::EMPTY
};
