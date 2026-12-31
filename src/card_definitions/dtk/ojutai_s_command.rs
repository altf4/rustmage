pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card with mana value 2 or less from your graveyard to the battlefield. You gain 4 life.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::gain_life(4),
            ],
        },
        SpellMode {
            text: "Return target creature card with mana value 2 or less from your graveyard to the battlefield. Counter target creature spell.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    max_mana: 2,
                    ..ObjectTarget::YOUR_GRAVEYARD
                })),
                TargetSpec::one(TargetRule::spell(CREATURE_KIND)),
            ]),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(1),
                Instruction::Counter,
            ],
        },
        SpellMode {
            text: "Return target creature card with mana value 2 or less from your graveyard to the battlefield. Draw a card.",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::draw(1),
            ],
        },
        SpellMode {
            text: "You gain 4 life. Counter target creature spell.",
            targets: one(TargetRule::spell(CREATURE_KIND)),
            program: &[Instruction::gain_life(4), Instruction::Counter],
        },
        SpellMode {
            text: "You gain 4 life. Draw a card.",
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(4), Instruction::draw(1)],
        },
        SpellMode {
            text: "Counter target creature spell. Draw a card.",
            targets: one(TargetRule::spell(CREATURE_KIND)),
            program: &[Instruction::Counter, Instruction::draw(1)],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
