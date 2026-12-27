pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::All,
            base: Some((4, 4)),
            keywords: Keywords::FLYING,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    ..CardRules::EMPTY
};
