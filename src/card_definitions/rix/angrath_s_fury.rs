// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(64),
            ])),
        ]),
        &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            Instruction::Damage(3),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Angrath, Minotaur Pirate",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
