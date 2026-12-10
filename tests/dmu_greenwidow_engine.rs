use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const DOMAIN: CardExtras = CardExtras {
    activation_generic_reductions: &[(
        0,
        ActivationGenericReduction::Stat {
            value: StatValue::ControllerDomain,
            multiplier: 1,
        },
    )],
    ..CardExtras::EMPTY
};
const RETURN: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 7,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnSourceToBattlefield { tapped: true },
            Instruction::GrantEntryResultPermanentAbility(
                SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
            ),
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Graveyard,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &DOMAIN,
    ..CardRules::EMPTY
};
const SHUFFLING_RETURN: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::RevealShuffleSelf),
        ..DOMAIN
    },
    ..RETURN
};

fn announce(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn return_permanent(game: &mut Game, card: CardId) {
    act(game, announce(card));
    pay(game);
    settle(game);
}

fn assert_exact_grant(game: &Game, player: Player, card: CardId) -> ObjectRef {
    let view = game.object_view(card);
    assert_eq!((view.zone, view.controller), (Zone::Battlefield, player));
    assert!(view.tapped && view.summoning_sick);
    assert!(!view.keywords.contains(Keywords::HASTE));
    assert!(game.observe(player).delayed_returns.is_empty());
    let grants = game.observe(player).self_granted_abilities.unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(
        grants[0].kind,
        SelfGrantedAbilityKind::ExileOnLeavingBattlefield
    );
    assert_eq!(grants[0].recipient, view.reference);
    assert_eq!(grants[0].expires_turn, None);
    assert!(grants[0].available);
    view.reference
}

#[test]
fn domain_funds_exact_graveyard_return_on_both_turns_and_grants_only_a_successful_entry() {
    struct ClearEntryRedirect;
    impl Drop for ClearEntryRedirect {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
        }
    }
    let _clear = ClearEntryRedirect;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    for (player, opposing_turn) in [(Player::P0, false), (Player::P1, true)] {
        let other = player.other();
        let mut game = scenario(player);
        game.state.active = if opposing_turn { other } else { player };
        game.state.priority = player;
        let source = spawn(&mut game, player, Card::HillGiant, Zone::Graveyard);
        let rival = spawn(&mut game, other, Card::HillGiant, Zone::Graveyard);
        let old = game.object_ref(source);
        let dual = put(&mut game, player, "Commercial District", Zone::Battlefield);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        game.state.objects[dual as usize].tapped = true;
        put(&mut game, other, "Island", Zone::Battlefield);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
        reject(&mut game, announce(rival));

        let mut phased = game.clone();
        phased.phase_out_batch(&[dual]);
        reject(&mut phased, announce(source));
        let mut stolen = game.clone();
        stolen.change_controller(stolen.object_ref(dual), other);
        reject(&mut stolen, announce(source));
        let mut colorless = game.clone();
        colorless.state.objects[forest as usize].tapped = true;
        colorless.state.players[player.index()].mana[5] += 1;
        reject(&mut colorless, announce(source));

        let action = announce(source);
        let available = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&available).unwrap();
        assert_eq!(indexed.snapshot(), available);

        act(&mut game, Action::TapMana { card: forest });
        let cost = game.mana_payment_domain().unwrap();
        assert_eq!(cost.generic, 5);
        assert_eq!(cost.required, [0, 0, 0, 0, 1, 0]);
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        let paid = game.snapshot();

        let mut stale = game.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
        assert_ne!(stale.object_ref(source), old);
        assert!(stale.observe(player).self_granted_abilities.is_none());

        let mut failed = game.clone();
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(Some(old)));
        settle(&mut failed);
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
        assert_eq!(failed.object_view(source).zone, Zone::Exile);
        assert!(failed.observe(player).self_granted_abilities.is_none());

        assert_eq!(game.snapshot(), paid);
        settle(&mut game);
        let entrant = assert_exact_grant(&game, player, source);
        assert_ne!(entrant, old);
        assert!(
            game.keywords(source)
                .contains(Keywords::REACH.union(Keywords::TRAMPLE))
        );
    }
}

fn pay_offering(game: &mut Game, player: Player, source: CardId) {
    let spell = put(game, player, "Fanatical Offering", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    let sacrifice = Action::ChooseAdditionalCost {
        object: game.object_ref(source),
    };
    for _ in 0..8 {
        match game.state.pending {
            Pending::AdditionalCost { .. } => act(game, sacrifice.clone()),
            Pending::PayCosts { .. } => pay(game),
            Pending::CastCosts { .. } => {
                choose(game, |action| {
                    matches!(action, Action::ChooseCastCost { .. })
                });
            }
            Pending::Priority => return,
            ref pending => panic!("unexpected payment choice {pending:?}"),
        }
    }
    panic!("sacrifice payment did not complete");
}

#[test]
fn the_ability_redirects_leaving_and_costs_until_removed_or_the_incarnation_ends() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Graveyard);
    return_permanent(&mut game, source);
    let entrant = assert_exact_grant(&game, player, source);

    let mut bounced = game.clone();
    bounced.move_object(source, Zone::Hand);
    assert_eq!(bounced.object_view(source).zone, Zone::Exile);
    let mut sacrifice = game.clone();
    pay_offering(&mut sacrifice, player, source);
    assert_eq!(sacrifice.object_view(source).zone, Zone::Exile);

    let mut suppressed = game.clone();
    let mask = put(&mut suppressed, player, "Witness Protection", Zone::Hand);
    cast(&mut suppressed, mask, Some(Target::Card(source)));
    settle(&mut suppressed);
    assert!(!suppressed.observe(player).self_granted_abilities.unwrap()[0].available);
    pay_offering(&mut suppressed, player, source);
    assert_eq!(suppressed.object_view(source).zone, Zone::Graveyard);

    let event = game.move_object(source, Zone::Exile);
    assert!(event.moved && event.destination == Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), entrant);
    assert!(game.observe(player).self_granted_abilities.is_none());
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn a_competing_replacement_keeps_its_shuffle_and_the_whole_destroy_batch_stays_atomic() {
    let shuffler = Card::from_name("Progenitus").unwrap();
    let _rules = fixture_rules::activate(&[(shuffler, &SHUFFLING_RETURN)]);
    let player = Player::P1;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, shuffler, Zone::Graveyard);
    let ordinary = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    return_permanent(&mut game, source);
    assert_exact_grant(&game, player, source);
    let spell = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ZoneReplacement { player });
    assert!(game.on_battlefield(source) && game.on_battlefield(ordinary));
    let saved = game.snapshot();

    for effect in [
        ZoneReplacementKind::Exile,
        ZoneReplacementKind::RevealShuffle,
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        settle(&mut branch);
        assert_eq!(branch.object_view(source).zone, Zone::Exile);
        assert_eq!(branch.object_view(ordinary).zone, Zone::Graveyard);
        assert_eq!(
            branch
                .observe(other)
                .zone_reveals
                .iter()
                .any(|reveal| { reveal.card == shuffler && reveal.from == Zone::Battlefield }),
            effect == ZoneReplacementKind::RevealShuffle,
        );
        branch.restore(&saved).unwrap();
        assert_eq!(branch.snapshot(), saved);
    }
}
