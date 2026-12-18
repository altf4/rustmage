pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::ExileGraveTargets,
            Instruction::IfExiledCreature { skip: 2 },
            Instruction::GainLife(PlayerSet::Controller, 3),
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 3,
                colored: [0, 0, 1, 0, 0, 0],
            },
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
