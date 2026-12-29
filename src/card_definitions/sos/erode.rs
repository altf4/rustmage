// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CREATURE,
            object(PLANESWALKER_KIND),
        ])),
        &[
            Instruction::DESTROY,
            Instruction::may_for(PlayerSet::TargetController, 1),
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
            },
        ],
    ),
    ..CardRules::EMPTY
};
