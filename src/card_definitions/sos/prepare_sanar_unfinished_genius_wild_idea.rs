// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Kinds(INSTANT_OR_SORCERY),
            1,
        ))],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/sanar_unfinished_genius_wild_idea"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
