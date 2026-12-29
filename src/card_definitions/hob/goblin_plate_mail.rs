pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ensure_army(Card::GoblinArmyToken),
        Instruction::Amass {
            player: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            subtype: &["Goblin"],
            remember: true,
        },
        Instruction::AttachSourceTo(AttachmentRecipient::Remembered),
    ])],
    activated: &[ActivatedAbility::equip(generic(4))],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    ..CardRules::EMPTY
};
