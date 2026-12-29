// Complete typed behavior from the pinned Oracle and XMage implementation.
const OPPONENT: TargetSpec = TargetSpec::one(TargetRule::OPPONENT);
const SACRIFICE: Instruction = Instruction::ChooseHalf {
    players: PlayerSet::Targeted,
    kind: EffectChoiceKind::Sacrifice,
    filter: SacrificeFilter {
        kinds: CREATURE_KIND,
        ..SacrificeFilter::ANY
    },
    round_up: true,
};
const DISCARD: Instruction = Instruction::ChooseHalf {
    players: PlayerSet::Targeted,
    kind: EffectChoiceKind::Discard,
    filter: SacrificeFilter::ANY,
    round_up: true,
};
const LOSE_LIFE: Instruction = Instruction::LoseLifeFraction {
    players: PlayerSet::Targeted,
    fraction: LifeFraction::HalfRoundedUp,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Sacrifice half the creatures",
            targets: TargetPlan::Single(OPPONENT),
            program: &[SACRIFICE],
        },
        SpellMode {
            text: "Discard half the hand",
            targets: TargetPlan::Single(OPPONENT),
            program: &[DISCARD],
        },
        SpellMode {
            text: "Sacrifice half the creatures and discard half the hand",
            targets: TargetPlan::Groups(&[OPPONENT, OPPONENT]),
            program: &[SACRIFICE, Instruction::SelectGroup(1), DISCARD],
        },
        SpellMode {
            text: "Lose half the life total",
            targets: TargetPlan::Single(OPPONENT),
            program: &[LOSE_LIFE],
        },
        SpellMode {
            text: "Sacrifice half the creatures and lose half the life total",
            targets: TargetPlan::Groups(&[OPPONENT, OPPONENT]),
            program: &[SACRIFICE, Instruction::SelectGroup(1), LOSE_LIFE],
        },
        SpellMode {
            text: "Discard half the hand and lose half the life total",
            targets: TargetPlan::Groups(&[OPPONENT, OPPONENT]),
            program: &[DISCARD, Instruction::SelectGroup(1), LOSE_LIFE],
        },
        SpellMode {
            text: "Sacrifice half the creatures, discard half the hand, and lose half the life total",
            targets: TargetPlan::Groups(&[OPPONENT, OPPONENT, OPPONENT]),
            program: &[
                SACRIFICE,
                Instruction::SelectGroup(1),
                DISCARD,
                Instruction::SelectGroup(2),
                LOSE_LIFE,
            ],
        },
    ]),
    mode_costs: Some(&[
        generic(1),
        generic(2),
        generic(3),
        generic(2),
        generic(3),
        generic(4),
        generic(5),
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    ..CardRules::EMPTY
};
