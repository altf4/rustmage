const OPPONENT_GRAVEYARD: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0));
const INTRINSIC: Keywords = Keywords::FLASH.union(Keywords::FLYING);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: INTRINSIC,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS.with_subtype("Rogue")],
            value: StatValue::AtLeast {
                value: &OPPONENT_GRAVEYARD,
                minimum: 8,
            },
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(1, AttackerFilter::Subtype("Rogue")),
        &[Instruction::mill(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
