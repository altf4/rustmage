pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ExileGraveyardArrival {
            from: TriggerObject::Event,
            result: ArrivalExile::Link,
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachedLinkedExileKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::DOUBLE_STRIKE)
                    .union(Keywords::DEATHTOUCH)
                    .union(Keywords::HASTE)
                    .union(Keywords::HEXPROOF_ABILITIES)
                    .union(Keywords::INDESTRUCTIBLE)
                    .union(Keywords::LIFELINK)
                    .union(Keywords::MENACE)
                    .union(Keywords::PROTECTION_ABILITIES)
                    .union(Keywords::REACH)
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::VIGILANCE),
            )],
        },
    ],
    ..CardRules::EMPTY
};
