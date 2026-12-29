pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::FLYING.union(Keywords::LIFELINK),
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[
            Instruction::MayPayLife {
                payer: LifePayer::Controller,
                amount: AmountValue::DeathEventPower,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::DeathEventPower),
        ],
    )],
    ..CardRules::EMPTY
};
