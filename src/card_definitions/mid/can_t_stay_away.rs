use rustmage_core::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultPermanentAbility(SelfGrantedAbilityKind::ExileOnDeath),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [1, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
