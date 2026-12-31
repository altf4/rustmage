pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand. Target player discards a card.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
            ],
        },
        SpellMode {
            text: "Return target creature card from your graveyard to your hand. Destroy target artifact.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                TargetSpec::one(TargetRule::permanent(ARTIFACT_KIND, TargetRelation::Any)),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Return target creature card from your graveyard to your hand. Kolaghan's Command deals 2 damage to any target.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                TargetSpec::one(TargetRule::Any),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::damage(2),
            ],
        },
        SpellMode {
            text: "Target player discards a card. Destroy target artifact.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::permanent(ARTIFACT_KIND, TargetRelation::Any)),
            ]),
            program: &[
                Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Target player discards a card. Kolaghan's Command deals 2 damage to any target.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::Any),
            ]),
            program: &[
                Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::SelectGroup(1),
                Instruction::damage(2),
            ],
        },
        SpellMode {
            text: "Destroy target artifact. Kolaghan's Command deals 2 damage to any target.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::permanent(ARTIFACT_KIND, TargetRelation::Any)),
                TargetSpec::one(TargetRule::Any),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::damage(2),
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
