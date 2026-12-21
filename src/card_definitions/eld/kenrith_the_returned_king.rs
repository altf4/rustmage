const fn ability(
    generic: u32,
    colored: [u32; 6],
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            generic,
            colored,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets,
        program,
    }
}

const PLAYER: TargetPlan = one(TargetRule::Player {
    opponent_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[
        ability(
            0,
            [0, 0, 0, 1, 0, 0],
            TargetPlan::NONE,
            &[Instruction::GrantCreatures {
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
            }],
        ),
        ability(
            1,
            [0, 0, 0, 0, 1, 0],
            one(TargetRule::Creature),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        ),
        ability(
            2,
            [1, 0, 0, 0, 0, 0],
            PLAYER,
            &[Instruction::GainLife(PlayerSet::Targeted, 5)],
        ),
        ability(
            3,
            [0, 1, 0, 0, 0, 0],
            PLAYER,
            &[Instruction::Draw(PlayerSet::Targeted, 1)],
        ),
        ability(
            4,
            [0, 0, 1, 0, 0, 0],
            one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[Instruction::ReturnToBattlefield],
        ),
    ],
    ..CardRules::EMPTY
};
