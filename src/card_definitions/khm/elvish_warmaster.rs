pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::other_enters_you(
            EntryPredicate::subtypes(&["Elf"]),
        )),
        &[Instruction::create_tokens(Card::from_catalogue_id(5310), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Subtype("Elf")],
            effect: BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::DEATHTOUCH,
            },
        }],
    )],
    ..CardRules::EMPTY
};
