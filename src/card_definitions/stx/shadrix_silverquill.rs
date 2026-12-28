const ANY_PLAYER: TargetRule = TargetRule::Player {
    opponent_only: false,
};
const PLAYERS: TargetPlan = TargetPlan::Groups(&[
    TargetSpec::one(ANY_PLAYER),
    TargetSpec::one(TargetRule::Grouped {
        base: &ANY_PLAYER,
        constraint: TargetGroupConstraint::OtherThanGroup(0),
    }),
]);
const INKLING: Instruction = Instruction::CreateTokens {
    players: PlayerSet::Targeted,
    token: Card::from_catalogue_id(8984),
    amount: AmountValue::Fixed(1),
    tapped: false,
};
const DRAW: Instruction = Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1));
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1));
const COUNTERS: Instruction = Instruction::PutCreatureCounters {
    creatures: CreatureSet::ControlledBy(PlayerSet::Targeted),
    kind: CounterKind::PlusOne,
    amount: 1,
    remember: false,
};
const SECOND: Instruction = Instruction::SelectGroup(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Choose neither benefit",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Create an Inkling and draw",
                targets: PLAYERS,
                program: &[INKLING, SECOND, DRAW, LOSE],
            },
            SpellMode {
                text: "Create an Inkling and place counters",
                targets: PLAYERS,
                program: &[INKLING, SECOND, COUNTERS],
            },
            SpellMode {
                text: "Draw and place counters",
                targets: PLAYERS,
                program: &[DRAW, LOSE, SECOND, COUNTERS],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
