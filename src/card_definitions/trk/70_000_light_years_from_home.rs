// Pinned Oracle and full XMage class: exile, then offer the former controller a basic land.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Creature,
            TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Spacecraft"),
            },
        ])),
        &[
            Instruction::Exile,
            Instruction::MayTargetController { skip: 1 },
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
