const DISCARD: Instruction = Instruction::DiscardThenDraw {
    players: PlayerSet::Targeted,
    count: DiscardCount::UpTo(AmountValue::ChosenX),
    bonus: 0,
};
const DAMAGE: Instruction = Instruction::DamageScaled(AmountValue::ChosenX);
const BOOST: Instruction = Instruction::GrowScaled {
    subject: Subject::Targets,
    amount: AmountValue::ChosenX,
    power: 1,
    toughness: 0,
};
const HASTE: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::HASTE,
};
const PLAYER: TargetRule = TargetRule::Player {
    opponent_only: false,
};
const WALKER: TargetRule = object(64);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Discard and redraw; Damage a creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(PLAYER),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                DISCARD,
                Instruction::SelectGroup(1),
                DAMAGE,
            ],
        },
        SpellMode {
            text: "Discard and redraw; Damage a planeswalker",
            targets: TargetPlan::Groups(&[TargetSpec::one(PLAYER), TargetSpec::one(WALKER)]),
            program: &[
                Instruction::SelectGroup(0),
                DISCARD,
                Instruction::SelectGroup(1),
                DAMAGE,
            ],
        },
        SpellMode {
            text: "Discard and redraw; Give a creature power and haste",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(PLAYER),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                DISCARD,
                Instruction::SelectGroup(1),
                BOOST,
                HASTE,
            ],
        },
        SpellMode {
            text: "Damage a creature; Damage a planeswalker",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Creature),
                TargetSpec::one(WALKER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                DAMAGE,
            ],
        },
        SpellMode {
            text: "Damage a creature; Give a creature power and haste",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Creature),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                BOOST,
                HASTE,
            ],
        },
        SpellMode {
            text: "Damage a planeswalker; Give a creature power and haste",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(WALKER),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                BOOST,
                HASTE,
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
