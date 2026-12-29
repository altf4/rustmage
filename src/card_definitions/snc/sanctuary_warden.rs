pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRemoveCounterFromControlledPermanent {
                bearer_kinds: CREATURE_KIND | PLANESWALKER_KIND,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::create_tokens(Card::from_catalogue_id(7240), 1),
        ],
    }],
    ..CardRules::EMPTY
};
