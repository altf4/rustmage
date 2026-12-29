// Complete Oracle/XMage: targeted own-graveyard union and an independent Pilot creation.
const OWN_GRAVE: TargetRule = TargetRule::in_your_graveyard(0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(CREATURE_KIND),
            TargetRule::Filtered {
                base: &OWN_GRAVE,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::create_tokens(Card(5422), 1),
        ],
    ),
    ..CardRules::EMPTY
};
