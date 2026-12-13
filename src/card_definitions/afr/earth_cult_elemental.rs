const ROLL: Instruction = Instruction::RollDice(DiceRollSpec::D20);

const fn band(minimum: i64, maximum: i64) -> Instruction {
    Instruction::IfDieResult {
        minimum,
        maximum,
        skip: 1,
    }
}

const ANY_PERMANENT: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    other: false,
    nonland: false,
    source_only: false,
    kinds: 0,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};

const fn sacrifice(players: PlayerSet, amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::Sacrifice,
        players,
        filter: ANY_PERMANENT,
        amount,
        optional_skip: None,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            ROLL,
            band(1, 9),
            sacrifice(PlayerSet::Each, 1),
            band(10, 19),
            sacrifice(PlayerSet::Opponent, 1),
            band(20, 20),
            sacrifice(PlayerSet::Opponent, 2),
        ],
    }],
    ..CardRules::EMPTY
};
