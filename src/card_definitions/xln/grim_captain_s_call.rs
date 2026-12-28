const fn recover(subtype: &'static str) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::ReturnGraveyardToHandMatching(SearchFilter::Subtype(subtype)),
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 0,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
        amount: 1,
        optional_skip: None,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            recover("Pirate"),
            recover("Vampire"),
            recover("Dinosaur"),
            recover("Merfolk"),
        ],
    ),
    ..CardRules::EMPTY
};
