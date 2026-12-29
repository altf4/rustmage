// Complete typed Oracle behavior; pinned direct Java and helper audit in provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LookAtLibraryTop],
    }],
    activated: &[ActivatedAbility::tap(&[
        Instruction::RevealTopDrawIfArtifact,
    ])],
    ..CardRules::EMPTY
};
