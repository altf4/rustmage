const PERMANENT: TargetSpec = TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER);
const SPELL: TargetSpec = TargetSpec::one(TargetRule::spell(ARTIFACT_KIND | ENCHANTMENT_KIND));
const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::PLAYER);
const GRAVEYARD: TargetSpec = TargetSpec::up_to(
    3,
    TargetRule::Grouped {
        base: &TargetRule::graveyard(0, TargetRelation::Any),
        constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(1),
    },
);
const SECOND: Instruction = Instruction::SelectGroup(1);
const COUNTERS: Instruction = Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2);
const SHUFFLE: Instruction = Instruction::ShuffleGraveyardTargets {
    library: ShuffleLibrary::Target(1),
    cards_group: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a permanent and counter a spell",
            targets: TargetPlan::Groups(&[PERMANENT, SPELL]),
            program: &[Instruction::RETURN_TO_HAND, SECOND, Instruction::Counter],
        },
        SpellMode {
            text: "Return a permanent and place counters",
            targets: TargetPlan::Groups(&[PERMANENT, CREATURE]),
            program: &[Instruction::RETURN_TO_HAND, SECOND, COUNTERS],
        },
        SpellMode {
            text: "Return a permanent and shuffle cards",
            targets: TargetPlan::Groups(&[PERMANENT, PLAYER, GRAVEYARD]),
            program: &[Instruction::RETURN_TO_HAND, SHUFFLE],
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
