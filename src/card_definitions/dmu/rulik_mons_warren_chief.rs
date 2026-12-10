const GOBLIN: Card = Card(5324);
const fn attack_trigger(program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    triggers: &[attack_trigger(&[
        Instruction::SelectLibraryToRememberEntryCount {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 1,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::BattlefieldTapped,
                public: false,
                maximum_mana_value: None,
            },
            kinds: 0,
        },
        Instruction::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::CreateTokens {
            token: GOBLIN,
            amount: 1,
            tapped: false,
        },
    ])],
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
