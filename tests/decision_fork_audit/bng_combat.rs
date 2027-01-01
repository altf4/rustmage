use super::*;

const EXCHANGE: CardRules = CardRules {
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::may_if(OptionalCondition::SourceCanExchangeWithCastSpell, 1),
            Instruction::ExchangeControlWithCastSpell,
        ],
    )],
    ..opener(3, 3)
};

pub(super) fn exercise(audit: &mut Audit) {
    attack_return(audit);
    ordered_attack_costs(audit);
    enlist_after_release(audit);
    face_down_exchange(audit);
    let mut t = Deal::new(&["Shock"])
        .other(&["Grizzly Bears"])
        .rules("Grizzly Bears", &EXCHANGE)
        .start(audit);
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::EffectOptional);
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(t.kind(), K::Retarget);
    assert_eq!(t.game().actor(), Some(P1));
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.game().observe(P0).stack[0].controller, P1);
    t.pass();
    assert_eq!(t.game().state.players[P0.index()].life, 18);
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).controller, P0);
}

fn attack_return(audit: &mut Audit) {
    const ATTACKER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackReturnControlledEnchantment],
        }],
        ..opener(4, 4)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Bear Cub", &ATTACKER)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let card = t.id("Grizzly Bears");
    t.act(Action::Attack { card });
    t.reject(Action::Attack {
        card: t.id("Bear Cub"),
    });
    let source = t.id(STARTER);
    let object = t.game().object_ref(source);
    t.act(Action::FinishAttackers);
    assert_eq!(t.kind(), K::AttackPayment);
    t.reject(Action::ChooseAttackReturn {
        object: t.game().object_ref(card),
    });
    t.act(Action::AbortAttackPayment);
    assert!(!t.game().object_view(card).tapped);
    t.act(Action::FinishAttackers);
    t.act(Action::ChooseAttackReturn { object });
    assert_eq!(t.game().object_view(source).zone, Zone::Hand);
    t.until(K::Blockers);
}

fn ordered_attack_costs(audit: &mut Audit) {
    const CONTRIBUTOR: CardRules = opener(2, 2);
    const ATTACKER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::AttackReturnControlledEnchantment,
                StaticAbilityFragment::AttackExert { trigger: None },
            ],
        }],
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::EnlistBonus,
            &[Instruction::ResolveEnlistBonus],
        )],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Bear Cub", &CONTRIBUTOR)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let card = t.id("Grizzly Bears");
    let attacker = t.game().object_ref(card);
    let contributor = t.game().object_ref(t.id("Bear Cub"));
    let object = t.game().object_ref(t.id(STARTER));
    t.act(Action::Attack { card });
    t.act(Action::FinishAttackers);
    t.act(Action::ChooseAttackExert { exert: true });
    t.act(Action::ChooseEnlist {
        contributor: Some(contributor),
    });
    assert_eq!(t.kind(), K::AttackPayment);
    t.act(Action::PayEnlist { contributor });
    t.reject(Action::PayEnlist { contributor });
    t.act(Action::PayAttackExert {
        attacker,
        ability_line: 1,
    });
    t.reject(Action::PayAttackExert {
        attacker,
        ability_line: 1,
    });
    t.act(Action::ChooseAttackReturn { object });
    t.until(K::Blockers);
    assert!(t.game().object_view(contributor.card).tapped);
    assert_eq!(t.game().observe(P0).exerted_this_turn, [attacker]);
    assert_eq!(t.game().stats(card).power, 4);
}

fn enlist_after_release(audit: &mut Audit) {
    let mut t = Deal::new(&[
        "Monastery Swiftspear",
        "Temporary Lockdown",
        "Floodtide Serpent",
        "Benalish Faithbonder",
    ])
    .begin(audit);
    t.open();
    t.mana();
    t.cast("Monastery Swiftspear", None);
    t.pass();
    let swift = t.id("Monastery Swiftspear");
    t.cast("Temporary Lockdown", None);
    t.pass(); // Prowess
    t.pass(); // Lockdown
    t.pass(); // Entry trigger
    assert_eq!(t.game().object_view(swift).zone, Zone::Exile);
    for name in ["Floodtide Serpent", "Benalish Faithbonder"] {
        t.cast(name, None);
        t.pass();
    }
    t.main_phase(3);
    t.until(K::Attackers);
    let enlisting = t.id("Benalish Faithbonder");
    for card in [t.id("Floodtide Serpent"), enlisting] {
        t.act(Action::Attack { card });
    }
    t.act(Action::FinishAttackers);
    let contributor = t.game().object_ref(swift);
    t.act(Action::ChooseEnlist {
        contributor: Some(contributor),
    });
    t.reject(Action::PayEnlist { contributor });
    t.reject(Action::ChooseAttackReturn {
        object: t.game().object_ref(t.id(STARTER)),
    });
    t.act(Action::ChooseAttackReturn {
        object: t.game().object_ref(t.id("Temporary Lockdown")),
    });
    t.until(K::Blockers);
    assert_ne!(t.game().object_ref(swift), contributor);
    assert!(t.game().object_view(swift).tapped);
    assert_eq!(t.game().stats(enlisting).power, 2);
}

fn face_down_exchange(audit: &mut Audit) {
    let mut t = Deal::new(&["Rattleclaw Mystic", "Turn Against"])
        .other(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &EXCHANGE)
        .rules("Bear Cub", &EXCHANGE)
        .start(audit);
    let mystic = named("Rattleclaw Mystic");
    t.act(Action::AnnounceMorph {
        card: t.id("Rattleclaw Mystic"),
    });
    t.pay();
    for _ in 0..2 {
        if t.kind() == K::OrderTriggers {
            t.first(K::OrderTriggers);
        }
    }
    t.pass();
    assert_eq!(t.game().observe(P1).face_down_spells[0].underlying, None);
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(
        t.game().observe(P1).face_down_spells[0].underlying,
        Some(mystic)
    );
    let second = ["Grizzly Bears", "Bear Cub"]
        .into_iter()
        .find(|name| t.game().object_view(t.id(name)).controller == P1)
        .unwrap();
    t.cast("Turn Against", Some(t.target(second)));
    t.pass();
    t.act(Action::ChooseOptional { accept: false });
    t.pass();
    t.pass();
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(
        t.game().observe(P1).face_down_spells[0].underlying,
        Some(mystic)
    );
    t.pass();
    assert_eq!(
        t.game().observe(P1).face_down_permanents[0].underlying,
        Some(mystic)
    );
    t.act(Action::Pass);
}
