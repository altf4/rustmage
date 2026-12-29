// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
        ]),
        &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            Instruction::damage(3),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Angrath, Minotaur Pirate",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
