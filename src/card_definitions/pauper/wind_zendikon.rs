const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::FLYING,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: BONUS,
    }),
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
            fragments: &[StaticAbilityFragment::AttachmentKeywords(BONUS.keywords)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(1),
                    creature_types: &["Elemental"],
                    colors: &[ChoiceColor::Blue],
                    base: Some((2, 2)),
                },
            )],
        },
    ],

    ..CardRules::EMPTY
};
