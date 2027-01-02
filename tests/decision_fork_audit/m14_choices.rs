//! Replay the distinct choices and public information introduced by M14.
use super::*;

#[test]
fn a_shield_chosen_for_all_recipients_replays_on_the_opponents_damage() {
    const PREVENT: CardRules = spell(&[Instruction::PreventChosenSourceDamageThisTurn]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Shock", "Opt"])
        .rules("Opt", &PREVENT)
        .start(&mut audit);
    t.cast("Shock", Some(Target::Player(P1)));
    let source = t.game().object_ref(t.id("Shock"));
    t.resolve("Opt");
    let choice = t.game().observe(P0).damage_source_choice.unwrap();
    assert!(choice.through_end_of_turn && choice.all_recipients);
    assert!(t.game().observe(P1).damage_source_choice.is_none());
    t.act(Action::ChooseDamageSource { source });
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 20);
    drop(t);
    audit.check(&[K::DamageSource]);
}

#[test]
fn the_chooser_can_exile_only_a_revealed_card_of_both_kind_and_color() {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::RevealTargetHandExileKindsOfColors {
                kinds: CREATURE_KIND,
                colors: colors::GREEN | colors::WHITE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &EXILE)
        .other(&[
            "Serra Angel",
            "Grizzly Bears",
            "Giant Growth",
            "Sengir Vampire",
        ])
        .start(&mut audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    let offer = t.game().observe(P0).hand_choice.unwrap();
    assert_eq!(offer.candidates.len(), 2);
    assert_eq!(t.game().observe(P0).known_hand.len(), 7);
    assert!(t.game().observe(P1).hand_choice.is_none());
    t.reject(Action::ChooseHandCard { object: None });
    for name in ["Giant Growth", "Sengir Vampire"] {
        t.reject(Action::ChooseHandCard {
            object: Some(t.game().object_ref(t.id(name))),
        });
    }
    let id = t.id("Serra Angel");
    t.act(Action::ChooseHandCard {
        object: Some(t.game().object_ref(id)),
    });
    assert_eq!(t.game().object_view(id).zone, Zone::Exile);
    drop(t);
    audit.check(&[K::HandCardChoice]);
}

#[test]
fn random_hand_publication_reconstructs_the_chosen_incarnation_on_the_sample_stream() {
    const REVEAL: CardRules = spell(&[Instruction::RevealRandomHandCard(PlayerSet::Opponent)]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &REVEAL)
        .other(&["Hill Giant", "Grizzly Bears", "Shock"])
        .start(&mut audit);
    t.cast("Opt", None);
    let before = t.game().state.rng;
    assert!(t.game().observe(P0).known_hand.is_empty());
    // The final pass checks both its fork from the live host and its successor
    // reconstructed from the sampled history, including the new public evidence.
    t.pass();
    let seen = t.game().observe(P0).known_hand;
    assert_eq!(seen.len(), 1);
    assert_eq!(t.game().observe(P1).known_hand, seen);
    assert_eq!(t.game().object_view(seen[0].card).zone, Zone::Hand);
    for viewer in [P0, P1] {
        let revealed = t.game().observe(viewer).zone_reveals;
        assert_eq!(revealed.len(), 1);
        assert_eq!(revealed[0].from, Zone::Hand);
        assert_eq!(revealed[0].owner, P1);
        assert_eq!(revealed[0].card, t.game().object_view(seen[0].card).card);
    }
    assert_ne!(before, t.game().state.rng);
    drop(t);
    audit.check(&[K::Priority]);
}

#[test]
fn resolution_color_replays_the_exact_protection_recipients() {
    const PROTECT: CardRules = spell(&[
        Instruction::ChooseColor,
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Colors(colors::WHITE)],
            effect: BattlefieldGroupEffect::GrantChosenColorProtection,
        },
    ]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt", "Savannah Lions", "Grizzly Bears"])
        .rules("Opt", &PROTECT)
        .start(&mut audit);
    t.resolve("Savannah Lions");
    t.resolve("Grizzly Bears");
    t.resolve("Opt");
    t.reject(Action::Pass);
    t.act(Action::ChooseResolutionColor {
        color: ChoiceColor::Red,
    });
    assert!(
        t.game()
            .keywords(t.id("Savannah Lions"))
            .contains(Keywords::PROTECTION_RED)
    );
    assert!(
        !t.game()
            .keywords(t.id("Grizzly Bears"))
            .contains(Keywords::PROTECTION_RED)
    );
    drop(t);
    audit.check(&[K::ResolutionColor]);
}

#[test]
fn a_doubled_token_event_replays_an_exact_aura_move_or_decline() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::kinds(ENCHANTMENT_KIND)),
            &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card::DrakeToken,
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::MayAttachEnteringAuraToRememberedEntrant,
            ],
        )],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for accept in [false, true] {
        let mut t = Deal::new(&["Doubling Season", "Hill Giant", "Pacifism"])
            .rules("Hill Giant", &OBSERVER)
            .start(&mut audit);
        t.resolve("Doubling Season");
        t.resolve("Hill Giant");
        let host = t.game().object_ref(t.id("Hill Giant"));
        t.cast("Pacifism", Some(Target::Card(host.card)));
        t.pass();
        t.pass();
        let aura = t.game().object_ref(t.id("Pacifism"));
        let offer = t.game().observe(P0).effect_choice.unwrap();
        assert_eq!(offer.kind, EffectChoiceKind::EnteringAuraRecipient { aura });
        assert_eq!(offer.candidates.len(), 2);
        t.reject(Action::ChooseEffectObject { object: host });
        let chosen = if accept {
            let object = offer.candidates[1];
            t.act(Action::ChooseEffectObject { object });
            object
        } else {
            t.act(Action::ChooseOptional { accept: false });
            host
        };
        assert_eq!(t.game().object_view(aura.card).attached_to, Some(chosen));
    }
    audit.check(&[K::EffectChoice]);
}
