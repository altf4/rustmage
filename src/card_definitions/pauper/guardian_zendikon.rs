pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 2,
            subject: DepartureSubject::AttachedToSource,
            destinations: &[crate::engine::Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::DEFENDER,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(1),
                    creature_types: &["Wall"],
                    colors: &[ChoiceColor::White],
                    base: Some((2, 6)),
                },
            )],
        },
    ],

    ..CardRules::EMPTY
};
