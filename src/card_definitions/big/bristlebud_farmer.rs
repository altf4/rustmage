// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 2)]),
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(SacrificeFilter::FOOD, 2),
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::may_recover_milled(MilledFilter::Permanent),
        ]),
    ],
    ..CardRules::EMPTY
};
