//! Origin permissions, independent casting alternatives and their exact payments.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ONE: ManaCost = ManaCost {
    colored: [0; 6],
    generic: 1,
};
const QUALIFIED: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SubtypeSpellAlternativeManaCost {
            subtype: "Curse",
            cost: ONE,
        }],
    }],
    ..CardRules::EMPTY
};
const PAID_OFFER: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileTopMayCastPaid]),
    ..CardRules::EMPTY
};
const CREATURE_FILTER: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const CURSE_WITH_COST: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    extras: &CardExtras {
        enchant_player: true,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: CREATURE_FILTER,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn alternative(
    g: &Game,
    source: CardId,
    spell: CardId,
    face: CastFace,
    origin: PaidCastOrigin,
) -> Action {
    Action::AnnounceCastWithManaAlternative {
        provider: g.object_ref(source),
        object: g.object_ref(spell),
        face,
        origin,
        cost: ONE,
        flash_surcharge: false,
    }
}

fn replay(g: &mut Game, action: Action) {
    let position = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let old = g.snapshot();
    let mut indexed = g.clone();
    indexed
        .apply_index(g.actor().unwrap(), g.revision(), position)
        .unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&old).unwrap();
    assert_eq!(indexed.snapshot(), old);
}

fn pay_with_card(g: &mut Game, id: CardId) {
    for _ in 0..12 {
        match g.state.pending {
            Pending::Priority | Pending::ResolutionCasts { .. } => return,
            Pending::CastCosts { .. } => choose(g, |a| matches!(a, Action::ChooseCastCost { .. })),
            Pending::AdditionalCost { .. } => {
                let object = g.object_ref(id);
                act(g, Action::ChooseAdditionalCost { object });
            }
            _ => pay(g),
        }
    }
    panic!("cast cost resolution did not finish");
}

#[test]
fn the_selected_aura_subtype_replaces_one_mana_base_but_keeps_the_tax_and_required_sacrifice() {
    let provider = Card::from_name("Anthem of Champions").unwrap();
    let curse = Card::from_name("Curse of Shaken Faith").unwrap();
    let scope = fixture_rules::activate(&[(provider, &QUALIFIED), (curse, &CURSE_WITH_COST)]);
    scope.pair_faces(Card::HillGiant, curse);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let a = spawn(&mut g, p, provider, Zone::Battlefield);
    let b = spawn(&mut g, p, provider, Zone::Battlefield);
    let theirs = spawn(&mut g, q, provider, Zone::Battlefield);
    put(&mut g, q, "Thalia, Guardian of Thraben", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
    let other_aura = put(&mut g, p, "Pacifism", Zone::Hand);
    let action = alternative(&g, a, spell, CastFace::Back, PaidCastOrigin::Ordinary);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut g, action.clone());
    let sacrifice = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, action.clone());
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    for invalid in [
        alternative(&g, a, spell, CastFace::Normal, PaidCastOrigin::Ordinary),
        alternative(&g, theirs, spell, CastFace::Back, PaidCastOrigin::Ordinary),
        alternative(
            &g,
            b,
            other_aura,
            CastFace::Normal,
            PaidCastOrigin::Ordinary,
        ),
    ] {
        reject(&mut g, invalid);
    }
    assert!(g.legal_actions().contains(&alternative(
        &g,
        b,
        spell,
        CastFace::Back,
        PaidCastOrigin::Ordinary
    )));
    replay(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay_with_card(&mut g, sacrifice);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.face, CastFace::Back);
    assert_eq!(receipt.payment, [0, 2, 0, 0, 0, 0]);
    assert_eq!(g.object_view(sacrifice).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(spell).card, curse);
    assert_eq!(g.state.objects[spell as usize].attached_to_player, Some(q));
}

#[test]
fn the_subtype_alternative_requires_an_independent_origin_and_works_in_a_paid_resolution_offer() {
    let provider = Card::from_name("Anthem of Champions").unwrap();
    let _rules =
        fixture_rules::activate(&[(provider, &QUALIFIED), (Card::Divination, &PAID_OFFER)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    let spell = put(&mut g, p, "Curse of Shaken Faith", Zone::Library);
    let ordinary = alternative(
        &g,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::Ordinary,
    );
    reject(&mut g, ordinary);
    let offer = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, offer, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(matches!(g.state.pending, Pending::ResolutionCasts { .. }));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    let action = alternative(
        &g,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::PaidResolution,
    );
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    let expired = alternative(
        &decline,
        source,
        spell,
        CastFace::Normal,
        PaidCastOrigin::Ordinary,
    );
    reject(&mut decline, expired);
    replay(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 1, 0, 0, 0, 0]
    );
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert_eq!(g.state.objects[spell as usize].attached_to_player, Some(q));
}

const ONE_WHITE: ManaCost = ManaCost {
    colored: [1, 0, 0, 0, 0, 0],
    generic: 1,
};
const ANGEL: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::SelfAlternativeManaAndGraveyardExile {
                mana: ONE_WHITE,
                kinds: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn grave_cost(g: &Game, spell: CardId, face: CastFace) -> Action {
    Action::AnnouncePrintedManaAndGraveyardExile {
        object: g.object_ref(spell),
        face,
        cost: ONE_WHITE,
        kinds: 1,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}
fn choose_clause(g: &mut Game, clause: CastCostClause) {
    let view = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let index = view
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == clause)
        .unwrap();
    act(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}
fn choose_cost_card(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::ChooseAdditionalCost { object });
}
fn choose_exile_clause(g: &mut Game) {
    choose_clause(
        g,
        CastCostClause::OriginGraveyardExile {
            kinds: 1,
            selected: None,
        },
    );
}

#[test]
fn a_printed_alternative_exiles_one_owned_creature_only_on_its_selected_face_and_payment_route() {
    let identity = Card::from_name("Angel of Finality").unwrap();
    let rules = fixture_rules::activate(&[(identity, &ANGEL)]);
    rules.pair_faces(Card::HillGiant, identity);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let angel = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
    let wrong_type = put(&mut g, p, "Island", Zone::Graveyard);
    let foreign = put(&mut g, q, "Bear Cub", Zone::Graveyard);
    let physical = grave_cost(&g, angel, CastFace::Back);
    reject(&mut g, physical.clone());
    let mut normal = g.clone();
    normal.state.players[p.index()].mana = [1, 0, 0, 0, 0, 3];
    act(&mut normal, Action::AnnounceBack { card: angel });
    pay(&mut normal);
    assert_eq!(
        normal.state.stack.last().unwrap().cast.unwrap().payment,
        [1, 0, 0, 0, 0, 3]
    );
    settle(&mut normal);
    assert!(normal.object_view(angel).is_creature());
    assert_eq!(normal.object_view(foreign).zone, Zone::Graveyard);
    let ours = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let wrong_face = grave_cost(&g, angel, CastFace::Normal);
    reject(&mut g, wrong_face);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, physical.clone());
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceBack { card: angel });
    replay(&mut g, physical);
    replay(&mut g, Action::BeginOrderedCosts);
    choose_exile_clause(&mut g);
    let view = g.observe(p).additional_cost.unwrap();
    assert_eq!(view.kind, EffectChoiceKind::ExileGraveyard);
    assert_eq!(view.candidates, [g.object_ref(ours), g.object_ref(other)]);
    for invalid in [foreign, wrong_type] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let mut alternate = g.clone();
    choose_cost_card(&mut alternate, other);
    choose_cost_card(&mut g, ours);
    choose_clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [1, 0, 0, 0, 0, 1]
    );
    settle(&mut g);
    assert_eq!(g.object_view(angel).card, identity);
    assert!(g.object_view(angel).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&g, angel), (3, 2));
    assert_eq!(g.object_view(ours).zone, Zone::Exile);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(alternate.object_view(other).zone, Zone::Exile);
    assert_eq!(alternate.object_view(ours).zone, Zone::Graveyard);
}

#[test]
fn a_hostile_mana_window_preserves_the_graveyard_and_a_funded_alternative_exiles_its_cost() {
    let identity = Card::from_name("Angel of Finality").unwrap();
    let _rules = fixture_rules::activate(&[(identity, &ANGEL)]);
    let opponent = Player::P0;
    let caster = opponent.other();
    let mut g = scenario(opponent);
    let target = put(&mut g, opponent, "Grizzly Bears", Zone::Battlefield);
    let witness = put(&mut g, opponent, "Witness Protection", Zone::Hand);
    cast(&mut g, witness, Some(Target::Card(target)));
    settle(&mut g);
    for _ in 0..64 {
        if g.state.active == caster && g.state.step == Step::Main1 {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!(g.actor(), Some(caster));
    g.state.players[caster.index()].mana = [8; 6];
    let prison = put(&mut g, caster, "Banishing Light", Zone::Hand);
    cast(&mut g, prison, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(witness),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    let treasure = put(&mut g, caster, "Minimus Containment", Zone::Hand);
    cast(&mut g, treasure, Some(Target::Card(prison)));
    settle(&mut g);
    let elf = put(&mut g, caster, "Llanowar Elves", Zone::Battlefield);
    let angel = spawn(&mut g, caster, identity, Zone::Hand);
    let material = put(&mut g, caster, "Hill Giant", Zone::Graveyard);
    let before = g.object_ref(material);
    g.state.players[caster.index()].mana = [0; 6];
    let cast = grave_cost(&g, angel, CastFace::Normal);
    let sacrifice = Action::TapGrantedMana {
        card: prison,
        grantor: g.object_ref(treasure),
        production: [1, 0, 0, 0, 0, 0],
    };
    let suppress = Action::ChooseAuraAttachment {
        object: g.object_ref(elf),
    };
    replay(&mut g, cast);
    // Mana abilities precede the ordered mana and nonmana payments (CR 601.2g-h).
    reject(&mut g, Action::BeginOrderedCosts);
    let mut paid = g.clone();
    act(&mut g, sacrifice.clone());
    assert_eq!(g.actor(), Some(opponent));
    act(&mut g, suppress.clone());
    assert_eq!(g.state.pending, Pending::ManaRollback { player: caster });
    for keep in [false, true] {
        let mut failed = g.clone();
        replay(&mut failed, Action::ChooseManaRollback { keep });
        assert!(failed.state.stack.is_empty());
        assert_eq!(failed.object_view(angel).zone, Zone::Hand);
        assert_eq!(failed.object_view(material).zone, Zone::Graveyard);
        assert_eq!(failed.object_ref(material), before);
        assert_eq!(
            failed.state.players[caster.index()].mana[0],
            u32::from(keep)
        );
        assert_eq!(failed.on_battlefield(prison), !keep);
    }
    act(&mut paid, Action::TapMana { card: elf });
    act(&mut paid, sacrifice);
    act(&mut paid, suppress);
    replay(&mut paid, Action::BeginOrderedCosts);
    choose_exile_clause(&mut paid);
    choose_cost_card(&mut paid, material);
    assert_eq!(paid.object_view(material).zone, Zone::Exile);
    choose_clause(&mut paid, CastCostClause::Mana);
    pay(&mut paid);
    settle(&mut paid);
    assert!(paid.on_battlefield(angel));
    assert_eq!(paid.object_view(material).zone, Zone::Exile);
    assert_eq!(
        paid.object_view(witness).attached_to,
        Some(paid.object_ref(elf))
    );
}

const BLUE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 0,
};
const GRAVE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        guarded_graveyard_alternative: Some(GuardedGraveyardAlternative {
            mana: BLUE,
            condition: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Giant"),
                basic: false,
                other: false,
                cards_only: false,
            }),
            exile_on_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GRAVE_PERMISSION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardDuringOwnTurn],
    }],
    ..CardRules::EMPTY
};
const RETURN_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::ReturnSpellToHand],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_noncreature_changeling_enables_the_graveyard_price_and_only_a_graveyard_exit_is_replaced() {
    let provider = Card::from_name("Doubling Season").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &GRAVE_SPELL),
        (Card::LightningBolt, &RETURN_SPELL),
        (provider, &GRAVE_PERMISSION),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Graveyard);
    let other = spawn(&mut g, q, Card::Divination, Zone::Graveyard);
    let counter = put(&mut g, q, "Counterspell", Zone::Hand);
    let bounce = spawn(&mut g, q, Card::LightningBolt, Zone::Hand);
    let destroy = put(&mut g, q, "Disenchant", Zone::Hand);
    put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let route = Action::AnnounceGraveyardAdditionalCosts { card: spell };
    g.state.players[p.index()].mana = BLUE.colored;
    reject(&mut g, route.clone());
    let giant = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert!(g.has_subtype(giant, "Giant") && !g.object_view(giant).is_creature());
    reject(
        &mut g,
        Action::AnnounceGraveyardAdditionalCosts { card: other },
    );
    let mut ordinary = g.clone();
    spawn(&mut ordinary, p, provider, Zone::Battlefield);
    ordinary.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
    act(&mut ordinary, Action::AnnounceCast { card: spell });
    pay(&mut ordinary);
    assert!(
        !ordinary
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .exile_on_graveyard
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(ordinary.state.players[p.index()].life, 21);
    replay(&mut g, route);
    pay(&mut g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert!(receipt.exile_on_graveyard);
    assert_eq!(receipt.payment, BLUE.colored);
    act(&mut g, Action::Pass);
    let mut returned = g.clone();
    cast(&mut returned, bounce, Some(Target::Spell(spell)));
    settle(&mut returned);
    assert_eq!(returned.object_view(spell).zone, Zone::Hand);
    let mut resolved = g.clone();
    settle(&mut resolved);
    assert_eq!(resolved.state.players[p.index()].life, 21);
    assert_eq!(resolved.object_view(spell).zone, Zone::Exile);
    cast(&mut g, destroy, Some(Target::Card(giant)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    if g.actor() == Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, counter, Some(Target::Spell(spell)));
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 20);
}

const CHOSEN_TOP: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::LookAtLibraryTop,
            StaticAbilityFragment::CastCreatureOfChosenTypeFromLibraryTop,
        ],
    }],
    ..CardRules::EMPTY
};
fn choose_type(g: &mut Game, player: Player, name: &str) -> CardId {
    let source = spawn(g, player, Card::GrizzlyBears, Zone::Hand);
    cast(g, source, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
    act(
        g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name(name).unwrap()),
        },
    );
    settle(g);
    source
}
fn visible_top(g: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    g.observe(viewer).known_library_top[owner.index()].map(|top| top.object)
}

#[test]
fn matching_library_creatures_use_the_actual_face_and_each_providers_own_live_choice() {
    let rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CHOSEN_TOP)]);
    let front = Card::from_name("Stormchaser Drake").unwrap();
    rules.pair_faces(front, Card::HillGiant);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let bear = choose_type(&mut g, p, "Bear");
    let giant = choose_type(&mut g, p, "Giant");
    let next = put(&mut g, p, "Bear Cub", Zone::Library);
    let modal = spawn(&mut g, p, front, Zone::Library);
    assert_eq!(visible_top(&g, p, p), Some(g.object_ref(modal)));
    assert_eq!(visible_top(&g, q, p), None);
    reject(&mut g, Action::AnnounceCast { card: modal });
    reject(&mut g, Action::AnnounceCast { card: next });
    let mut blank = g.clone();
    let suppress = put(&mut blank, p, "Witness Protection", Zone::Hand);
    cast(&mut blank, suppress, Some(Target::Card(giant)));
    settle(&mut blank);
    reject(&mut blank, Action::AnnounceBack { card: modal });
    assert_eq!(visible_top(&blank, p, p), Some(blank.object_ref(modal)));
    let suppress_bear = put(&mut blank, p, "Witness Protection", Zone::Hand);
    cast(&mut blank, suppress_bear, Some(Target::Card(bear)));
    settle(&mut blank);
    assert!(!blank.can_look_library_top(p));
    let draw = put(&mut blank, p, "Divination", Zone::Hand);
    cast(&mut blank, draw, None);
    settle(&mut blank);
    assert_eq!(visible_top(&blank, p, p), None);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut g, Action::AnnounceBack { card: modal });
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 3];
    replay(&mut g, Action::AnnounceBack { card: modal });
    assert_ne!(visible_top(&g, p, p), Some(g.object_ref(next)));
    assert_eq!(visible_top(&g, q, p), None);
    pay(&mut g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.face, receipt.origin, receipt.payment),
        (CastFace::Back, Zone::Library, [0, 0, 0, 1, 0, 3])
    );
    assert_eq!(visible_top(&g, p, p), Some(g.object_ref(next)));
    settle(&mut g);
    assert_eq!(g.object_view(modal).card, Card::HillGiant);
}

#[test]
fn a_matching_creature_type_on_a_kindred_artifact_or_land_does_not_grant_a_play() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CHOSEN_TOP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    choose_type(&mut g, p, "Giant");
    for name in ["Firdoch Core", "Forest", "Bear Cub", "Chomping Changeling"] {
        let mut branch = g.clone();
        let top = put(&mut branch, p, name, Zone::Library);
        assert_eq!(visible_top(&branch, p, p), Some(branch.object_ref(top)));
        assert_eq!(visible_top(&branch, p.other(), p), None);
        if name == "Chomping Changeling" {
            replay(&mut branch, Action::AnnounceCast { card: top });
            pay(&mut branch);
            assert_eq!(
                branch.state.stack.last().unwrap().cast.unwrap().origin,
                Zone::Library
            );
        } else {
            if name == "Firdoch Core" {
                assert!(branch.has_subtype(top, "Giant"));
            }
            reject(&mut branch, Action::AnnounceCast { card: top });
            reject(&mut branch, Action::PlayLand { card: top });
        }
    }
}
