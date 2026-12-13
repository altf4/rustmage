const PERMANENT: TargetSpec = TargetSpec::one(object(1 | 64));
const SPELL: TargetSpec = TargetSpec::one(TargetRule::SpellKinds {
    kinds: 16 | 32,
    excluded: 0,
});
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const GRAVEYARD: TargetSpec = TargetSpec {
    min: 0,
    max: 3,
    rule: TargetRule::Grouped {
        base: &TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(1),
    },
};
const SECOND: Instruction = Instruction::SelectGroup(1);
const COUNTERS: Instruction = Instruction::PutCounters {
    subject: Subject::Targets,
    kind: CounterKind::PlusOne,
    amount: 2,
};
const SHUFFLE: Instruction = Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
    player_group: 1,
    cards_group: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a permanent and counter a spell",
            targets: TargetPlan::Groups(&[PERMANENT, SPELL]),
            program: &[Instruction::ReturnToHand, SECOND, Instruction::Counter],
        },
        SpellMode {
            text: "Return a permanent and place counters",
            targets: TargetPlan::Groups(&[PERMANENT, CREATURE]),
            program: &[Instruction::ReturnToHand, SECOND, COUNTERS],
        },
        SpellMode {
            text: "Return a permanent and shuffle cards",
            targets: TargetPlan::Groups(&[PERMANENT, PLAYER, GRAVEYARD]),
            program: &[Instruction::ReturnToHand, SHUFFLE],
        },
        SpellMode {
            text: "Counter a spell and place counters",
            targets: TargetPlan::Groups(&[SPELL, CREATURE]),
            program: &[Instruction::Counter, SECOND, COUNTERS],
        },
        SpellMode {
            text: "Counter a spell and shuffle cards",
            targets: TargetPlan::Groups(&[SPELL, PLAYER, GRAVEYARD]),
            program: &[Instruction::Counter, SHUFFLE],
        },
        SpellMode {
            text: "Place counters and shuffle cards",
            targets: TargetPlan::Groups(&[CREATURE, PLAYER, GRAVEYARD]),
            program: &[COUNTERS, SHUFFLE],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
