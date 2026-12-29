const KEYWORDS: Keywords = Keywords::REACH.union(Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCardTypes(CREATURE_KIND),
                creature_types: &["Elemental"],
                colors: &[],
                base: Some((4, 4)),
            }),
            StaticAbilityFragment::AttachmentKeywords(KEYWORDS),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: LAND_KIND,
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};
