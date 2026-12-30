const OWN_TURN: KeywordGrant = KeywordGrant::source(Keywords::DEATHTOUCH).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(OWN_TURN)],
    }],
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(2),
        Instruction::DiscardOneMatchingOr {
            filter: SearchFilter::Artifact,
            otherwise: 2,
        },
    ])],
    ..CardRules::EMPTY
};
