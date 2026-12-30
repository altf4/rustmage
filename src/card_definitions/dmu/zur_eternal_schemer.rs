pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ENCHANTMENT_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::DEATHTOUCH
                .union(Keywords::LIFELINK)
                .union(Keywords::HEXPROOF),
        ))],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ENCHANTMENT_KIND),
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
        }),
        &[Instruction::AnimateTargetsWithManaValueBase],
    )],
    ..CardRules::EMPTY
};
