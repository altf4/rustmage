pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Human"],
            creature_only: false,
            other: false,
            legendary: true,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Black],
        )),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::create_tokens(Card::from_catalogue_id(5241), 1),
        ],
    )],
    ..CardRules::EMPTY
};
