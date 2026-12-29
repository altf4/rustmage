pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Each,
            token: Card::from_catalogue_id(6972),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(7)),
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    )],
    ..CardRules::EMPTY
};
