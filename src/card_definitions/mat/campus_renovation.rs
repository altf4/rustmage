pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 16 | 32,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        &[
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::ExileTopPlay {
                amount: 2,
                next_turn: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
