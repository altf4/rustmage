const OPPONENT: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: true,
});
const REANIMATION: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: 2,
});
const REMOVAL: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: 3,
});

const DISCARD: Instruction = Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2));
const RETURN: Instruction = Instruction::ReturnTargets(ReturnSpec::OWNER);
const DESTROY: Instruction = Instruction::Destroy;
const SECOND: Instruction = Instruction::SelectGroup(1);
const THIRD: Instruction = Instruction::SelectGroup(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "No modes",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Discard",
            targets: TargetPlan::Single(OPPONENT),
            program: &[DISCARD],
        },
        SpellMode {
            text: "Reanimate",
            targets: TargetPlan::Single(REANIMATION),
            program: &[RETURN],
        },
        SpellMode {
            text: "Discard and reanimate",
            targets: TargetPlan::Groups(&[OPPONENT, REANIMATION]),
            program: &[DISCARD, SECOND, RETURN],
        },
        SpellMode {
            text: "Destroy",
            targets: TargetPlan::Single(REMOVAL),
            program: &[DESTROY],
        },
        SpellMode {
            text: "Discard and destroy",
            targets: TargetPlan::Groups(&[OPPONENT, REMOVAL]),
            program: &[DISCARD, SECOND, DESTROY],
        },
        SpellMode {
            text: "Reanimate and destroy",
            targets: TargetPlan::Groups(&[REANIMATION, REMOVAL]),
            program: &[RETURN, SECOND, DESTROY],
        },
        SpellMode {
            text: "Discard, reanimate, and destroy",
            targets: TargetPlan::Groups(&[OPPONENT, REANIMATION, REMOVAL]),
            program: &[DISCARD, SECOND, RETURN, THIRD, DESTROY],
        },
    ]),
    mode_counts: Some(&[0, 1, 1, 2, 1, 2, 2, 3]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 2, 0, 0, 0],
            generic: 2,
        }),
        unkicked_mode_count: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
