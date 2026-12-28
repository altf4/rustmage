const PREVENT: ReplacementSpec = ReplacementSpec::PreventDamageToControlledPlaneswalkers(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Kinds(PLANESWALKER_KIND),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
