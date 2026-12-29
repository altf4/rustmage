pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FoodsSacrificed,
        &[Instruction::create_tokens(Card(5304), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Forage,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[
                TargetPredicate::OtherThanSource,
                TargetPredicate::Subtype("Squirrel"),
            ],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
        }],
    )],
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::OTHER_YOURS.with_subtype("Squirrel"),
            Keywords::MENACE,
        ))],
    }],
    ..CardRules::EMPTY
};
