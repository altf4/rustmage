//! Dragon's Maze games. Verify resolved spells, paid costs, and exact incarnations
//! using only the same observations that are available to the player.
use rustmage::*;
use rustmage_core::cards::colors;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/dgm.json");
const DECKS: &str = include_str!("../data/decks/dgm-set.json");
const MEMBERS: usize = 156;

const BATTALION: &str = "An attacker earned its battalion bonus alongside at least two allies";
const BLOODRUSH: &str = "A discarded creature pumped a friendly attacker";
const CIPHER: &str = "Hidden Strings moved from the stack to exile encoded on a creature";
const COPY: &str = "A copy of Hidden Strings was cast from exile for free";
const DETAIN: &str = "Lyev Decree prevented combat and activations on the same opposing creature";
const EVOLVE: &str = "A larger entrant caused a Krasis to gain a counter";
const EXTORT: &str = "Paying one mana for extort drained one life";
const OVERLOAD: &str = "A targetless overloaded spell enhanced multiple friendly creatures";
const POPULATE: &str = "Populate copied the selected creature token";
const SCAVENGE: &str = "A scavenged card gave counters equal to its graveyard power";
const UNLEASH: &str = "Rakdos Drake entered with its optional counter";
const FUSE: &str = "Both halves of a fused spell took effect for one combined payment";
const GATES: &str = "A Gatekeeper rewarded control of two or more Gates";
const WURM: &str = "Advent of the Wurm made a 5/5 trampler";
const VOICE: &str = "A Voice of Resurgence token counted its controller's creatures";

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|o| o.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|o| o.reference == reference)
}

fn creatures(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(move |o| o.controller == player && o.zone == Zone::Battlefield && o.is_creature())
}

struct Paid {
    original: ObjectRef,
    moved: ObjectRef,
    name: &'static str,
    origin: Zone,
    power: i128,
}

#[derive(Default)]
struct Maze {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    mulligans: [u8; 2],
    costs: BTreeMap<u64, Paid>,
    cipher_copy: Option<ObjectRef>,
}

type Event = (&'static str, Value);

struct Resolution<'a> {
    before: &'a Observation,
    after: &'a Observation,
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
}

impl<'a> Resolution<'a> {
    fn completed(before: &'a Observation, after: &'a Observation, action: &Action) -> Option<Self> {
        let packet = before.resolving.as_ref().or_else(|| {
            matches!(action, Action::Pass)
                .then(|| before.stack.last())
                .flatten()
        })?;
        if after
            .stack
            .iter()
            .chain(after.resolving.as_ref())
            .any(|p| p.id == packet.id)
        {
            return None;
        }
        let (source, card) = packet.source_identity()?;
        Some(Self {
            before,
            after,
            packet,
            source,
            name: card.name(),
        })
    }

    fn new_token(&self, subtype: &str) -> Option<&ObjectView> {
        creatures(self.after, self.packet.controller).find(|o| {
            o.is_token()
                && o.entered_this_turn
                && o.has_subtype(subtype)
                && exact(self.before, o.reference).is_none()
        })
    }

    fn activated(&self, paid: Paid) -> Option<Event> {
        let target = self.packet.targets.first()?.object?;
        let old = exact(self.before, target)?;
        let new = exact(self.after, target)?;
        assert_eq!(old.controller, self.packet.controller);
        assert_eq!(paid.original.card, self.source.card);
        let spent = exact(self.before, paid.moved)?;
        let details = json!({"cost":paid.original,"card":paid.name,"moved":paid.moved,
            "target":target,"power":[old.power,new.power],"toughness":[old.toughness,new.toughness],
            "counters":[old.counters.plus_one,new.counters.plus_one],"source_power":paid.power});
        match paid.origin {
            Zone::Hand => {
                assert_eq!(spent.zone, Zone::Graveyard);
                assert!(old.attacking);
                let toughness = match paid.name {
                    "Pyrewild Shaman" => 1,
                    "Rubblebelt Maaka" => 3,
                    _ => return None,
                };
                assert_eq!(
                    (new.power - old.power, new.toughness - old.toughness),
                    (3, toughness)
                );
                Some((BLOODRUSH, details))
            }
            Zone::Graveyard => {
                assert_eq!(spent.zone, Zone::Exile);
                assert!(paid.power > 0);
                assert_eq!(
                    new.counters.plus_one,
                    old.counters.plus_one + paid.power as u64
                );
                Some((SCAVENGE, details))
            }
            _ => None,
        }
    }

    fn triggered(&self, action: &Action) -> Option<Event> {
        let p = self.packet.controller;
        let seat = p.index();
        if let Action::PayResolutionMana { payment } = *action
            && (matches!(self.name, "Tithe Drinker" | "Pontiff of Blight")
                || self
                    .packet
                    .attachment_trigger
                    .as_ref()
                    .is_some_and(|g| g.granting_card.name() == "Pontiff of Blight"))
        {
            assert!(matches!(payment, [1, 0, 0, 0, 0, 0] | [0, 0, 1, 0, 0, 0]));
            let foe = p.other().index();
            let life = |v: &Observation| [v.players[seat].life, v.players[foe].life];
            let [us, them] = life(self.before);
            assert_eq!(life(self.after), [us + 1, them - 1]);
            return Some((
                EXTORT,
                json!({"payment":payment,"life":[life(self.before),life(self.after)]}),
            ));
        }
        Some(match self.name {
            "Tajic, Blade of the Legion" | "Boros Mastiff" => {
                let old = exact(self.before, self.source).filter(|o| o.attacking)?;
                let new = exact(self.after, self.source)?;
                let attackers = self.before.creatures_attacked_this_turn;
                assert!(attackers >= 3);
                if self.name == "Boros Mastiff" {
                    if old.keywords.contains(Keywords::LIFELINK) {
                        return None;
                    }
                    assert!(new.keywords.contains(Keywords::LIFELINK));
                } else {
                    assert_eq!(
                        (new.power, new.toughness),
                        (old.power + 5, old.toughness + 5)
                    );
                }
                (
                    BATTALION,
                    json!({"attackers":attackers,"power":[old.power,new.power],
                    "lifelink":new.keywords.contains(Keywords::LIFELINK)}),
                )
            }
            "Battering Krasis" | "Renegade Krasis" => {
                let entrant = exact(self.before, self.packet.event_object.as_ref()?.object)?;
                let old = exact(self.before, self.source)?;
                let new = exact(self.after, self.source)?;
                if !entrant.is_creature()
                    || entrant.controller != p
                    || (entrant.power <= old.power && entrant.toughness <= old.toughness)
                {
                    return None;
                }
                assert_ne!(entrant.reference, self.source);
                assert_eq!(new.counters.plus_one, old.counters.plus_one + 1);
                (
                    EVOLVE,
                    json!({"entrant":entrant.reference,"stats":[entrant.power,entrant.toughness],
                    "krasis":[old.power,old.toughness],"counters":[old.counters.plus_one,new.counters.plus_one]}),
                )
            }
            "Voice of Resurgence" => {
                let token = self.new_token("Elemental")?;
                let count = creatures(self.after, p).count() as i128;
                assert_eq!(token.colors, colors::GREEN | colors::WHITE);
                assert_eq!((token.power, token.toughness), (count, count));
                (VOICE, json!({"token":token.reference,"creatures":count}))
            }
            "Sunspire Gatekeepers" | "Opal Lake Gatekeepers" => {
                let gates: Vec<_> = self
                    .before
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield && o.controller == p && o.has_subtype("Gate")
                    })
                    .map(|o| o.reference)
                    .collect();
                assert!(gates.len() >= 2);
                let reward = if self.name == "Sunspire Gatekeepers" {
                    let token = self.new_token("Knight")?;
                    assert_eq!((token.power, token.toughness), (2, 2));
                    assert!(token.keywords.contains(Keywords::VIGILANCE));
                    json!({"knight":token.reference})
                } else {
                    let old = &self.before.players[seat];
                    let new = &self.after.players[seat];
                    if new.hand_count == old.hand_count {
                        return None;
                    }
                    // With an empty hand, each Scrivener can replace the first
                    // draw once. Later draws see the card already in hand.
                    let replacements = if old.hand_count == 0 {
                        creatures(self.before, p)
                            .filter(|o| o.name == "Blood Scrivener")
                            .count()
                    } else {
                        0
                    };
                    let drawn = 1 + replacements;
                    assert_eq!(new.hand_count, old.hand_count + drawn);
                    assert_eq!(new.library_count + drawn, old.library_count);
                    assert_eq!(new.life, old.life - replacements as i128);
                    json!({"hand":[old.hand_count,new.hand_count],
                           "scriveners":replacements,"life":[old.life,new.life]})
                };
                (GATES, json!({"gates":gates,"reward":reward}))
            }
            _ => return None,
        })
    }

    fn fused(&self, cast: CastInfo) -> Option<Event> {
        let player = self.packet.controller;
        let seat = player.index();
        let target = || self.packet.targets.first()?.object;
        let result = match self.name {
            "Alive // Well" => {
                let centaur = self.new_token("Centaur")?;
                let count = creatures(self.after, player).count();
                let gain = self.after.players[seat].life - self.before.players[seat].life;
                assert_eq!((centaur.power, centaur.toughness), (3, 3));
                assert_eq!(gain, 2 * count as i128);
                json!({"centaur":centaur.reference,"creatures":count,"life_gain":gain})
            }
            "Armed // Dangerous" => {
                let old = exact(self.before, target()?)?;
                let new = exact(self.after, old.reference)?;
                let lure = self.packet.targets.get(1)?.object?;
                exact(self.after, lure)?;
                assert_eq!(
                    (new.power, new.toughness),
                    (old.power + 1, old.toughness + 1)
                );
                assert!(new.keywords.contains(Keywords::DOUBLE_STRIKE));
                assert!(self.after.all_blockers_required.contains(&lure));
                json!({"armed":old.reference,"dangerous":lure,"power":[old.power,new.power]})
            }
            "Turn // Burn" if target()? == self.packet.targets.get(1)?.object? => {
                // Require a creature that would have survived either half alone.
                let old = exact(self.before, target()?)?;
                if old.is_token() || old.modified || old.damage != 0 || old.toughness <= 2 {
                    return None;
                }
                let dead = object(self.after, old.id)?;
                assert_ne!(old.reference, dead.reference);
                assert_eq!(dead.zone, Zone::Graveyard);
                json!({"target":old.reference,"toughness":old.toughness,"graveyard":dead.reference})
            }
            "Give // Take" if target()? == self.packet.targets.get(1)?.object? => {
                let old = exact(self.before, target()?)?;
                let new = exact(self.after, old.reference)?;
                let drawn =
                    self.after.players[seat].hand_count - self.before.players[seat].hand_count;
                assert_eq!(drawn as u64, old.counters.plus_one + 3);
                assert_eq!(new.counters.plus_one, 0);
                json!({"target":old.reference,"prior_counters":old.counters.plus_one,"drawn":drawn})
            }
            "Profit // Loss" => {
                let ally = creatures(self.before, player).next()?;
                let enemy =
                    creatures(self.before, player.other()).find(|o| o.toughness - o.damage > 1)?;
                let better = exact(self.after, ally.reference)?;
                let worse = exact(self.after, enemy.reference)?;
                assert_eq!(
                    (better.power, better.toughness),
                    (ally.power + 1, ally.toughness + 1)
                );
                assert_eq!(
                    (worse.power, worse.toughness),
                    (enemy.power - 1, enemy.toughness - 1)
                );
                json!({"ally":ally.reference,"enemy":enemy.reference,
                    "power":[[ally.power,better.power],[enemy.power,worse.power]]})
            }
            _ => return None,
        };
        assert_eq!(cast.origin, Zone::Hand);
        let (colored, generic) = self.packet.source_identity()?.1.cost();
        assert_eq!(
            cast.payment.iter().sum::<u32>(),
            colored.iter().sum::<u32>() + generic
        );
        assert!(
            cast.payment
                .iter()
                .zip(colored)
                .all(|(paid, need)| *paid >= need)
        );
        Some((FUSE, json!({"payment":cast.payment,"result":result})))
    }

    fn spell(&self) -> Option<Event> {
        let cast = self.packet.cast?;
        if cast.face == CastFace::Fused {
            return self.fused(cast);
        }
        let controller = self.packet.controller;
        Some(match self.name {
            "Weapon Surge" | "Dragonshift" if cast.method == CastMethod::Overload => {
                assert!(self.packet.targets.is_empty());
                let (total, blue, red) = if self.name == "Weapon Surge" {
                    (2, 0, 1)
                } else {
                    (7, 2, 2)
                };
                assert_eq!(cast.payment.iter().sum::<u32>(), total);
                assert!(cast.payment[1] >= blue && cast.payment[3] >= red);
                let mut group = Vec::new();
                for old in creatures(self.before, controller) {
                    let new = exact(self.after, old.reference)?;
                    if self.name == "Weapon Surge" {
                        assert!(new.keywords.contains(Keywords::FIRST_STRIKE));
                        // Layer 7d swaps the stats after the layer 7c bonus.
                        // Fluxcharger can switch in response to the cast.
                        let delta = if self
                            .before
                            .power_toughness_switches
                            .contains(&old.reference)
                        {
                            (0, 1)
                        } else {
                            (1, 0)
                        };
                        assert_eq!(
                            (new.power - old.power, new.toughness - old.toughness),
                            delta
                        );
                    } else {
                        assert!(
                            new.has_subtype("Dragon") && new.keywords.contains(Keywords::FLYING)
                        );
                        assert_eq!(new.colors, colors::BLUE | colors::RED);
                    }
                    group.push(old.reference);
                }
                if group.len() < 2 {
                    return None;
                }
                (OVERLOAD, json!({"group":group,"payment":cast.payment}))
            }
            "Lyev Decree" => {
                let mut detained = Vec::new();
                for target in &self.packet.targets {
                    let Some(row) = target.object.and_then(|r| exact(self.after, r)) else {
                        continue;
                    };
                    assert_ne!(row.controller, controller);
                    let locks = self
                        .after
                        .source_linked_effects
                        .as_deref()
                        .unwrap_or_default();
                    for kind in [
                        SourceLinkedEffectKind::CombatLockUntilNextTurn,
                        SourceLinkedEffectKind::PreventActivationsUntilNextTurn,
                    ] {
                        assert!(locks.iter().any(|l| l.source == self.source
                            && l.controller == controller
                            && l.kind == kind
                            && l.recipient == row.reference));
                    }
                    detained.push(row.reference);
                }
                if detained.is_empty() {
                    return None;
                }
                (DETAIN, json!({"detained":detained}))
            }
            "Advent of the Wurm" => {
                let token = self.new_token("Wurm")?;
                assert_eq!((token.power, token.toughness), (5, 5));
                assert!(token.keywords.contains(Keywords::TRAMPLE));
                (WURM, json!({"wurm":token.reference}))
            }
            _ => return None,
        })
    }
}

impl Maze {
    fn note(&mut self, coverage: &mut Coverage, before: &Observation, (event, details): Event) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event":event,"turn":before.turn,"step":before.step,
                "revision":before.revision,"viewer":before.viewer,"details":details}));
        }
    }

    // Preserve the exact card that left as a cost. A granting permanent
    // can have a different name and power from the card being scavenged.
    fn committed(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        for packet in &after.stack {
            if !matches!(
                packet.kind,
                StackKind::Spell | StackKind::ActivatedAbility { .. }
            ) || before.stack.iter().any(|p| p.id == packet.id)
            {
                continue;
            }
            let Some((source, card)) = packet.source_identity() else {
                continue;
            };
            if packet.kind == StackKind::Spell
                && card.name() == "Hidden Strings"
                && let Some(cast) = packet.cast
                && cast.origin == Zone::Exile
            {
                let copy = self.cipher_copy.take().expect("chose the exiled copy");
                assert_eq!(copy.card, source.card);
                assert_ne!(copy, source);
                assert_eq!(cast.method, CastMethod::Free);
                assert_eq!(cast.payment, [0; 6]);
                assert_eq!(packet.targets.len(), 2);
                assert!(packet.targets.iter().all(|target| target.object.is_some()));
                assert_ne!(packet.targets[0].object, packet.targets[1].object);
                self.note(
                    coverage,
                    before,
                    (
                        COPY,
                        json!({"exiled_copy":copy,"card":source,"id":packet.id,
                    "targets":packet.targets,"payment":cast.payment}),
                    ),
                );
            }
            if !matches!(packet.kind, StackKind::ActivatedAbility { .. }) || packet.is_copy {
                continue;
            }
            let Some(old) = object(before, source.card) else {
                continue;
            };
            let Some(new) = object(after, source.card) else {
                continue;
            };
            if matches!(
                (old.zone, new.zone),
                (Zone::Hand, Zone::Graveyard) | (Zone::Graveyard, Zone::Exile)
            ) {
                assert_ne!(old.reference, new.reference);
                self.costs.insert(
                    packet.id,
                    Paid {
                        original: old.reference,
                        moved: new.reference,
                        name: old.name,
                        origin: old.zone,
                        power: old.power,
                    },
                );
            }
        }
    }

    fn choice(before: &Observation, after: &Observation, action: &Action) -> Option<Event> {
        let player = before.viewer;
        match *action {
            Action::ChooseEntryUnleash { counter: true } => {
                let entry = before.entry_unleash.as_ref()?;
                let source = entry.entrant?;
                let drake = object(after, source.card)?;
                assert_eq!(entry.card.name(), "Rakdos Drake");
                assert_eq!(drake.zone, Zone::Battlefield);
                assert_ne!(source, drake.reference);
                assert_eq!(drake.counters.plus_one, 1);
                assert_eq!((drake.power, drake.toughness), (2, 3));
                Some((
                    UNLEASH,
                    json!({"entrant":source,"drake":drake.reference,
                    "counter":drake.counters.plus_one}),
                ))
            }
            Action::ChooseEffectObject { object: selected } => {
                let packet = before.resolving.as_ref()?;
                let (source, card) = packet.source_identity()?;
                let old = exact(before, selected)?;
                match card.name() {
                    "Hidden Strings"
                        if matches!(
                            before.effect_choice.as_ref()?.kind,
                            EffectChoiceKind::Cipher { .. }
                        ) =>
                    {
                        assert!(old.is_creature() && old.controller == player);
                        let exiled = object(after, source.card)?;
                        assert_eq!(exiled.zone, Zone::Exile);
                        assert_ne!(exiled.reference, source);
                        assert!(after.temporary_abilities.iter().any(|grant| grant.encoded
                            && grant.permanent
                            && grant.grantor == exiled.reference
                            && grant.recipient == selected
                            && grant.granting_card == card));
                        Some((
                            CIPHER,
                            json!({"spell":source,"exiled":exiled.reference,"bearer":selected}),
                        ))
                    }
                    "Wake the Reflections" | "Scion of Vitu-Ghazi" => {
                        assert!(old.is_creature() && old.is_token() && old.controller == player);
                        let mut copies = creatures(after, player)
                            .filter(|o| o.is_token() && exact(before, o.reference).is_none());
                        let copy = copies.next()?;
                        assert!(copies.next().is_none() && copy.entered_this_turn);
                        assert_eq!((copy.name, copy.colors), (old.name, old.colors));
                        assert!(exact(after, selected).is_some());
                        Some((
                            POPULATE,
                            json!({"source":source,"token":old.name,"selected":selected,
                            "new":copy.reference,"colors":copy.colors}),
                        ))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn target(view: &Observation, name: &str, target: Target) -> Option<i16> {
        let p = view.viewer;
        if let Target::Player(player) = target {
            return (player == p.other()).then_some(70);
        }
        let Target::Card(id) = target else {
            return None;
        };
        let o = object(view, id)?;
        let item = view.announcing.as_ref();
        if matches!(name, "Give // Take" | "Turn // Burn")
            && item
                .and_then(|s| s.targets.first())
                .is_some_and(|t| t.target == target)
        {
            return Some(100);
        }
        let friendly = item.is_some_and(|s| matches!(s.kind, StackKind::ActivatedAbility { .. }))
            || matches!(
                name,
                "Weapon Surge"
                    | "Dragonshift"
                    | "Phytoburst"
                    | "Unflinching Courage"
                    | "Armed"
                    | "Dangerous"
                    | "Armed // Dangerous"
                    | "Give"
                    | "Take"
                    | "Give // Take"
            )
            || (name == "Mutant's Prey" && view.targeting_group.unwrap_or(0) == 0);
        if friendly != (o.controller == p) {
            return None;
        }
        let priority = if name == "Hidden Strings" {
            if o.is_creature() && !o.tapped {
                95
            } else if !o.tapped {
                65
            } else {
                10
            }
        } else if o.is_creature() {
            80 + i16::from(o.keywords.contains(Keywords::FLYING)) * 5 + o.power.clamp(0, 8) as i16
        } else {
            5
        };
        Some(priority)
    }

    // Use only visible cards and the legal menu. Keep the bloodrush cards
    // for an attack and cast split spells together once both halves are funded.
    fn priority(&self, view: &Observation, actions: &[Action], pass: usize) -> usize {
        let p = view.viewer;
        if p != view.active || !view.stack.is_empty() {
            return pass;
        }
        let attacking =
            matches!(view.step, Step::Attackers | Step::Blockers) && !view.attackers.is_empty();
        let main = matches!(view.step, Step::Main1 | Step::Main2);
        if !main && !attacking {
            return pass;
        }
        let own = creatures(view, p).count();
        let opposing = creatures(view, p.other()).count();
        let token = creatures(view, p).any(ObjectView::is_token);
        let hold = view.step == Step::Main1
            && !self.seen.contains(BLOODRUSH)
            && creatures(view, p).any(|o| !o.tapped && !o.summoning_sick)
            && view.objects.iter().any(|o| {
                o.owner == p
                    && o.zone == Zone::Hand
                    && matches!(o.name, "Rubblebelt Maaka" | "Pyrewild Shaman")
            });
        let score = |action: &Action| -> Option<i16> {
            let (card, target) = match *action {
                Action::AnnounceActivate { card, .. }
                | Action::BeginActivate { card, .. }
                | Action::Activate { card, .. } => {
                    let o = object(view, card)?;
                    if attacking
                        && o.zone == Zone::Hand
                        && matches!(o.name, "Pyrewild Shaman" | "Rubblebelt Maaka")
                    {
                        return Some(150);
                    }
                    if !main {
                        return None;
                    }
                    return match (o.name, o.zone) {
                        ("Thrashing Mossdog", Zone::Graveyard) if own > 0 => Some(136),
                        ("Rot Farm Skeleton", Zone::Graveyard)
                            if view.players[p.index()].library_count > 12 =>
                        {
                            Some(72)
                        }
                        (
                            "Feral Animist" | "Beetleform Mage" | "Kraul Warrior",
                            Zone::Battlefield,
                        ) if !hold && view.step == Step::Main1 && !o.summoning_sick => Some(54),
                        _ => None,
                    };
                }
                _ if attacking || hold => return None,
                Action::AnnounceGraveyardGrant { .. } if own > 0 => return Some(138),
                Action::AnnounceOverload { .. } if own >= 2 => return Some(140),
                Action::AnnounceSplit {
                    card,
                    half: SplitHalf::Both,
                    ..
                } => {
                    let okay = match object(view, card)?.name {
                        "Armed // Dangerous" | "Give // Take" => own > 0,
                        "Turn // Burn" | "Far // Away" => opposing > 0,
                        "Profit // Loss" => own > 0 && opposing > 0,
                        _ => true,
                    };
                    return okay.then_some(145);
                }
                Action::AnnounceSplit {
                    half: SplitHalf::Left,
                    ..
                } if self.seen.contains(FUSE) && own > 0 => return Some(58),
                Action::AnnounceCast { card } | Action::BeginCast { card, .. } => (card, None),
                Action::Cast { card, target, .. } => (card, target),
                _ => return None,
            };
            let o = object(view, card)?;
            let quality = match o.name {
                "Battering Krasis"
                | "Renegade Krasis"
                | "Tithe Drinker"
                | "Varolz, the Scar-Striped" => 128,
                "Hidden Strings" if own > 0 => 133,
                "Wake the Reflections" if token => 135,
                "Scion of Vitu-Ghazi" | "Advent of the Wurm" => 126,
                "Tajic, Blade of the Legion"
                | "Sunspire Gatekeepers"
                | "Boros Mastiff"
                | "Rakdos Drake" => 120,
                "Uncovered Clues" if own > 0 => 120,
                "Lyev Decree" if opposing > 0 && own > 0 => 116,
                "Drown in Filth" | "Putrefy" | "Mutant's Prey" | "Warped Physique"
                | "Fatal Fumes"
                    if opposing > 0 =>
                {
                    108
                }
                "Weapon Surge"
                | "Dragonshift"
                | "Hidden Strings"
                | "Lyev Decree"
                | "Wake the Reflections"
                | "Drown in Filth"
                | "Putrefy"
                | "Mutant's Prey"
                | "Warped Physique"
                | "Fatal Fumes" => return None,
                "Rubblebelt Maaka" | "Pyrewild Shaman"
                    if own != 0 && !self.seen.contains(BLOODRUSH) =>
                {
                    return None;
                }
                "Phytoburst" | "Unflinching Courage" if own == 0 => return None,
                _ if o.is_creature() => 96,
                _ => 74,
            };
            let bonus = if let Some(t) = target {
                Self::target(view, o.name, t)? / 10
            } else {
                0
            };
            Some(quality + bonus)
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| score(a).map(|s| (s, i)))
            .max()
            .map_or(pass, |(_, i)| i)
    }
}

impl Mechanics for Maze {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let player = view.viewer;
        if let Some(i) = actions.iter().position(|a| *a == Action::Mulligan) {
            let used = self.mulligans[player.index()];
            let lands = view
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Hand && o.owner == player && o.card.is_land())
                .count();
            return ((used < 2 && !(2..=5).contains(&lands)) || (used < 4 && lands == 0))
                .then_some(i);
        }
        if actions.iter().any(|a| matches!(a, Action::Bottom { .. })) {
            return actions
                .iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    let Action::Bottom { card } = *a else {
                        return None;
                    };
                    let row = object(view, card)?;
                    (!row.card.is_land()).then_some((row.card.fixed_mana_value(), i))
                })
                .max()
                .map(|(_, i)| i);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        if let Some(pass) = actions.iter().position(|a| *a == Action::Pass) {
            return Some(self.priority(view, actions, pass));
        }
        // Give the battalion creatures time to assemble on small boards.
        // The legal menu still enforces Riot Piker's mandatory attacks.
        if !self.seen.contains(BATTALION)
            && view.turn <= 16
            && view.attackers.is_empty()
            && actions.iter().any(|a| matches!(a, Action::Attack { .. }))
            && creatures(view, player)
                .any(|o| matches!(o.name, "Boros Mastiff" | "Tajic, Blade of the Legion"))
            && creatures(view, player)
                .filter(|o| {
                    !o.tapped && (!o.summoning_sick || o.keywords.contains(Keywords::HASTE))
                })
                .count()
                < 3
            && let Some(finish) = actions.iter().position(|a| *a == Action::FinishAttackers)
        {
            return Some(finish);
        }
        let score = |a: &Action| -> Option<i16> {
            match *a {
                Action::ChooseEntryUnleash { counter: true } => Some(120),
                Action::PayResolutionMana { .. } => Some(120),
                Action::CastExiledDuringResolution { .. } => Some(120),
                Action::ChooseEffectObject { object: reference } => {
                    let o = exact(view, reference)?;
                    match view.effect_choice.as_ref()?.kind {
                        EffectChoiceKind::Cipher { .. } => Some(
                            80 + 10 * i16::from(o.keywords.contains(Keywords::FLYING))
                                + 5 * i16::from(!o.tapped && !o.summoning_sick),
                        ),
                        EffectChoiceKind::RememberPermanents { .. } if o.is_token() => {
                            Some(70 + o.power.clamp(0, 12) as i16)
                        }
                        _ => None,
                    }
                }
                Action::ChooseTarget { target } => {
                    let (_, card) = view.announcing.as_ref()?.source_identity()?;
                    Self::target(view, card.name(), target)
                }
                _ => None,
            }
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| score(a).map(|s| (s, i)))
            .max()
            .map(|(_, i)| i)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if *action == Action::Mulligan {
            self.mulligans[before.viewer.index()] += 1;
        }
        if let Action::CastExiledDuringResolution { object: copy, .. } = *action
            && let Some(row) = exact(before, copy)
            && row.name == "Hidden Strings"
        {
            assert!(self.seen.contains(CIPHER));
            assert_eq!(row.zone, Zone::Exile);
            assert!(
                before
                    .resolution_free_casts
                    .as_ref()
                    .unwrap()
                    .remaining
                    .contains(&copy)
            );
            self.cipher_copy = Some(copy);
        }
        if let Some(end) = after.outcome {
            assert!(after.actor.is_none() && after.actions.is_empty());
            let lost = |p: Player| after.players[p.index()].life <= 0;
            match end {
                Outcome::Winner(winner) => assert!(
                    !lost(winner) && lost(winner.other()),
                    "unexpected finish on turn {} after {action:?}",
                    after.turn
                ),
                Outcome::Draw => assert!(lost(Player::P0) && lost(Player::P1)),
            }
        }
        self.committed(coverage, before, after);
        if let Some(event) = Self::choice(before, after, action) {
            self.note(coverage, before, event);
        }
        let Some(result) = Resolution::completed(before, after, action) else {
            return;
        };
        let event = match result.packet.kind {
            StackKind::Spell => result.spell(),
            StackKind::TriggeredAbility { .. } => result.triggered(action),
            StackKind::ActivatedAbility { .. } => self
                .costs
                .remove(&result.packet.id)
                .and_then(|paid| result.activated(paid)),
            _ => None,
        };
        if let Some((event, details)) = event {
            self.note(
                coverage,
                before,
                (
                    event,
                    json!({"source":result.source,"name":result.name,
                "packet":result.packet.id,"result":details}),
                ),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn dragons_maze_complete_games_exercise_all_ten_guilds() {
    let allowed = members(SET, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    let mut opponents = BTreeMap::<&str, BTreeSet<&str>>::new();
    let mut seeds = BTreeSet::new();
    for (i, pair) in workload.pairings.iter().enumerate() {
        assert_ne!(pair.p0, pair.p1);
        assert!(opponents.entry(&pair.p0).or_default().insert(&pair.p1));
        assert!(opponents.entry(&pair.p1).or_default().insert(&pair.p0));
        let starts: BTreeSet<_> = pair
            .runs
            .iter()
            .map(|run| (run.starting_player, run.swap_decks))
            .collect();
        assert_eq!(starts.len(), 4);
        seeds.extend(pair.runs.iter().map(|run| run.seed));
        run_pair::<Maze>("dgm", &workload, &allowed, i, &mut coverage);
    }
    assert_eq!(opponents.len(), 8);
    assert!(opponents.values().all(|pair| pair.len() == 2));
    assert_eq!(seeds.len(), 16);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    let required = [
        BATTALION, BLOODRUSH, CIPHER, COPY, DETAIN, EVOLVE, EXTORT, OVERLOAD, POPULATE, SCAVENGE,
        UNLEASH, FUSE, GATES, VOICE, WURM,
    ];
    let missing: Vec<_> = required
        .into_iter()
        .filter(|event| !coverage.events.contains_key(*event))
        .collect();
    assert!(
        missing.is_empty(),
        "missing {missing:?}, observed {:?}",
        coverage.events
    );
}

#[test]
fn every_dragons_maze_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    let mut halves = BTreeSet::new();
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
        if let Some((left, right)) = name.split_once(" // ") {
            let faces = card
                .fuse_faces()
                .unwrap_or_else(|| panic!("missing fuse on {name}"));
            for (face, label) in faces.into_iter().zip([left, right]) {
                assert!(face.is_supported(), "gated {label}");
                assert_eq!(face.split_parent(), Some(card));
                assert_eq!(face.info().oracle_id, Some(oracle.as_str()), "{label}");
                assert_eq!(face.name(), label);
                assert!(halves.insert(face));
            }
        }
    }
    assert_eq!(halves.len(), 30);
}
