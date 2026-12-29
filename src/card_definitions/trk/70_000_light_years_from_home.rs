// Pinned Oracle and full XMage class: exile, then offer the former controller a basic land.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CREATURE,
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Spacecraft"),
            },
        ])),
        &[
            Instruction::EXILE,
            Instruction::may_for(PlayerSet::TargetController, 1),
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
