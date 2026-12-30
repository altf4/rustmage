pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[
            Instruction::EXILE_LINKED,
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Spirit"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Red],
            ))
        },
        one(TargetRule::LinkedExileCard {
            ability_origin: None,
        }),
        &[Instruction::GrantExiledTargetFreeCastWithBottomReplacement],
    )],
    ..CardRules::EMPTY
};
