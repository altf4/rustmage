const BONUS: Stats = Stats {
    power: 2,
    toughness: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ReturnEventCardToHand],
    )],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};
