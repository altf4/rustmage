const CREATURES: TargetSpec = TargetSpec {
    rule: TargetRule::Creature,
    min: 0,
    max: 2,
};
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const RETURN: Instruction = Instruction::ReturnToHand;
const SCRY: Instruction = Instruction::Scry(2);
const DRAW: Instruction = Instruction::Draw(PlayerSet::Controller, 2);
const ILLUSION: Instruction = Instruction::CreateSizedTokenForTargetPlayer {
    token: Card(9598),
    size: AmountValue::TargetPlayerHandSize,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "No modes",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Return creatures",
            targets: TargetPlan::Single(CREATURES),
            program: &[RETURN],
        },
        SpellMode {
            text: "Scry and draw",
            targets: TargetPlan::NONE,
            program: &[SCRY, DRAW],
        },
        SpellMode {
            text: "Return creatures, scry and draw",
            targets: TargetPlan::Single(CREATURES),
            program: &[RETURN, SCRY, DRAW],
        },
        SpellMode {
            text: "Create an Illusion",
            targets: TargetPlan::Single(PLAYER),
            program: &[ILLUSION],
        },
        SpellMode {
            text: "Return creatures and create an Illusion",
            targets: TargetPlan::Groups(&[CREATURES, PLAYER]),
            program: &[RETURN, Instruction::SelectGroup(1), ILLUSION],
        },
        SpellMode {
            text: "Scry, draw and create an Illusion",
            targets: TargetPlan::Single(PLAYER),
            program: &[SCRY, DRAW, ILLUSION],
        },
        SpellMode {
            text: "All three modes",
            targets: TargetPlan::Groups(&[CREATURES, PLAYER]),
            program: &[RETURN, SCRY, DRAW, Instruction::SelectGroup(1), ILLUSION],
        },
    ]),
    mode_counts: Some(&[0, 1, 1, 2, 1, 2, 2, 3]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 2, 0, 0, 0, 0],
            generic: 2,
        }),
        unkicked_mode_count: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
