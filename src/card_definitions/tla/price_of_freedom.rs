// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(LAND_KIND | ARTIFACT_KIND)),
        &[
            Instruction::DESTROY,
            Instruction::may_for(PlayerSet::TargetController, 1),
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
