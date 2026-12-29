const BONUS: ScalingModifier = ScalingModifier::source(EIGHT_CARDS, 2, 1);

const EIGHT_CARDS: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
    minimum: 8,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Rogue"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Opponent, 2)],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::DEATHTOUCH).when(EIGHT_CARDS),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
        },
    ],
    ..CardRules::EMPTY
};
