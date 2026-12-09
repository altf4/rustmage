pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(
            Keywords::TRAMPLE.union(Keywords::HASTE),
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyToken {
            subject: Subject::Source,
            amount: 2,
        }],
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6961)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
