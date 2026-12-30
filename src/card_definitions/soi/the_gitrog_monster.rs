pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::may_sacrifice(SacrificeFilter::LAND, 1),
                Instruction::Skip(1),
                Instruction::SacrificePermanentSubject(Subject::Source),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LandCardsEnterYourGraveyard,
            &[Instruction::draw(1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
    }],
    ..CardRules::EMPTY
};
